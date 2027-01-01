#!/usr/bin/env python3
"""limit_mutants.py : the 39 mutants of the request limit, once, as entries of mutants.txt and as rows of the test's table.
   entries: print the entries; rows: print the rows. Each: id, covers, file, case, comment, find, replace, with, without."""
import sys
L,I,E,S,A='ops/limit.rs','ops/issuer.rs','ops/edge.rs','settle/settlement.rs','run/assemble.rs'
CONST={L:'LIMIT',I:'ISSUER',E:'EDGE',S:'SETTLEMENT',A:'ASSEMBLE'}
COV={L:'card.limit',I:'card.issuer',E:'card.edge',S:'rules-6.4',A:'applied-version'}
STEP='the test of single steps in §9.6'; CHAIN='the test on the assembled chain in §9.7'
REF='        if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {\n            return REFUSED_BY_LIMIT;\n        }'
IFN='        if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {'
NEXT='        // An accepted leg has `n < N <= 65,535`; of the numbers that fit the field only 65,535 itself wraps.\n        auth.set_limit_next((n as u16).wrapping_add(1));'
SETN='        auth.set_limit_next((n as u16).wrapping_add(1));'
USED='        if auth.cycle_requests() >= auth.request_limit() {\n            return REFUSED_BY_LIMIT;\n        }'
COUNT='        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));'
OTHER='AuthSlot(slot.with_owned(u64::MAX))'
def untested(cond): return f'        if {cond} {{\n            return WITHIN_LIMIT;\n        }}\n'+IFN
RESET='        if self.k.rules_version() >= 5 {\n            self.auth(account).set_cycle_requests(0);\n        }'
ONE='            self.auth(account).set_cycle_requests(0);'
SETL='    if auth.request_limit() == 0 {\n        auth.set_request_limit(rec.primary_value as u16);\n    }'
ROUTE='    if rec.op_scratch[ROUTE_SCRATCH] != ROUTE_AGREES {\n        return response::DECLINED_NO_ROUTE;\n    }\n'
OPEN='    if auth.status() != ACCOUNT_IS_OPEN {\n        return response::DECLINED_NOT_OPEN;\n    }\n'
LIM='    if rules_version >= 5 && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {\n        return response::DECLINED_LIMIT;\n    }'
FUNDS='    // In 128 bits, where the difference is exact for any slot.\n    let left = i128::from(auth.open_to_buy()).wrapping_sub(i128::from(auth.holds_window()));\n    if i128::from(rec.primary_value) > left {\n        return response::DECLINED_FUNDS;\n    }'
M=[
('BELOW-WINDOW',L,'K14','A leg below `window_base` is not tested.',IFN,untested(f'n < u64::from({OTHER}.window_base())'),'window_base()) {\n            return WITHIN_LIMIT;','>='),
('BEYOND-LOG',L,'K11','A leg beyond the sixteen entries of the decision log is not tested.',IFN,untested(f'n >= u64::from({OTHER}.window_base()) + 16'),'window_base()) + 16 {\n            return WITHIN_LIMIT;','n < u64::from(AuthSlot'),
('TAKEN-ENTRY',L,'K10','A leg whose log entry is taken is not tested. `card.issuer` can be a batch behind, so the operator notes the legs of each\n# window of an hour itself.',
 '        let mut auth = AuthSlot(slot);\n        if auth.request_limit() == 0 {\n            return WITHIN_LIMIT;\n        }',
 '        static TAKEN: std::sync::Mutex<std::collections::BTreeSet<(u32, u64)>> = std::sync::Mutex::new(std::collections::BTreeSet::new());\n        let taken = !TAKEN.lock().unwrap().insert((LegPayload(&rec.payload).approval_slot(), rec.timestamp_ns / 3_600_000_000_000));\n        let mut auth = AuthSlot(slot);\n        if auth.request_limit() == 0 || taken {\n            return WITHIN_LIMIT;\n        }','auth.request_limit() == 0 || taken {','with_owned'),
('NOT-OPEN',L,'K6','A leg of an account that is not open is not tested.',IFN,untested(f'{OTHER}.status() != 1'),'.status() != 1 {\n            return WITHIN_LIMIT;','window_base'),
('WRONG-ISSUER',L,'K3','A leg that carries another issuer is not tested.',IFN,untested('rec.op_scratch[1] != 1'),'rec.op_scratch[1] != 1 {\n            return WITHIN_LIMIT;','with_owned'),
('AMOUNT',L,'K3','A request for more than the open-to-buy, which is declined for its amount, is not counted.',IFN,untested(f'rec.primary_value > {OTHER}.open_to_buy()'),'.open_to_buy() {\n            return WITHIN_LIMIT;','op_scratch'),
('NEXT-STAYS',L,'K1','`limit_next` stays when the limit is used up.',SETN+'\n'+USED,USED+'\n'+SETN,'return REFUSED_BY_LIMIT;\n        }\n        auth.set_limit_next(','auth.set_limit_next((n as u16).wrapping_add(1));\n        if'),
('NEXT-IS-NUMBER',L,'K1','`limit_next` becomes the number itself.',SETN,'        auth.set_limit_next(n as u16);','auth.set_limit_next(n as u16);','wrapping_add'),
('OVERTAKEN-COUNTED',L,'K8','An overtaken request is counted like one in turn, and not refused.',REF+'\n'+NEXT,
 '        if n > u64::from(u16::MAX) {\n            return REFUSED_BY_LIMIT;\n        }\n        auth.set_limit_next(auth.limit_next().max((n as u16).wrapping_add(1)));','auth.limit_next().max(','n < '),
('OVERTAKEN-FREE',L,'K8','An overtaken request is within the limit and not counted.',IFN,untested('n < u64::from(auth.limit_next())'),'if n < u64::from(auth.limit_next()) {\n            return WITHIN_LIMIT;','set_'),
('OVERTAKEN-USES-ONE',L,'K7','An overtaken or repeated request is refused and uses up one of the limit all the same.',IFN,
 '        if n < u64::from(auth.limit_next()) && auth.cycle_requests() < auth.request_limit() {\n            auth.set_cycle_requests(auth.cycle_requests() + 1);\n        }\n'+IFN,'auth.set_cycle_requests(auth.cycle_requests() + 1);','WITHIN_LIMIT'),
('LEFT-OUT-COUNTED',L,'K9','The numbers that a request passes over are counted with it.',SETN+'\n'+USED+'\n'+COUNT,
 '        let passed_over = n as u16 - auth.limit_next();\n'+SETN+'\n'+USED+'\n        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1 + passed_over));','wrapping_add(1 + passed_over)','max('),
('ONE-MORE',L,'K1','One request more than the limit is within it.','auth.cycle_requests() >= auth.request_limit()','auth.cycle_requests() > auth.request_limit()','auth.cycle_requests() > auth.request_limit()','>='),
('CLOSE-CLEARS-NEXT',S,'K21','The cycle close clears `limit_next` too.',ONE,ONE+'\n            self.auth(account).set_limit_next(0);','self.auth(account).set_limit_next(0);','set_request_limit'),
('CLOSE-CLEARS-LIMIT',S,'K21','The cycle close takes the limit away.',ONE,ONE+'\n            self.auth(account).set_request_limit(0);','self.auth(account).set_request_limit(0);','set_limit_next'),
('NEVER-RESET',S,'K21','The count is never set back.',RESET,'','','set_cycle_requests'),
('FIRST-OF-MONTH',S,'K22','The count is set back with the first day of a month and not with the cycle.',
 '            let auth = self.auth(account);\n            let closes = auth.status() == ACCOUNT_IS_OPEN && auth.cycle_day() == day_of_month;\n            if closes && u32::from(self.ledger(account).cycles_closed()) < self.k.statements() {\n                self.cut_statement(account, day, due_day(day_of(self.now), day_of_month));\n            }',
 '            let mut auth = self.auth(account);\n            let closes = auth.status() == ACCOUNT_IS_OPEN && auth.cycle_day() == day_of_month;\n            let count = auth.cycle_requests();\n            if closes && u32::from(self.ledger(account).cycles_closed()) < self.k.statements() {\n                self.cut_statement(account, day, due_day(day_of(self.now), day_of_month));\n                auth.set_cycle_requests(count);\n            }\n            if self.k.rules_version() >= 5 && dom(day + 1) == 1 {\n                auth.set_cycle_requests(0);\n            }',
 'dom(day + 1) == 1 {\n                auth.set_cycle_requests(0);','set_limit_next'),
('EVERY-DAY',S,'K18','The count is set back by every step that closes a day.','            self.derive_open_to_buy(account);',
 '            if !closed.is_empty() && self.k.rules_version() >= 5 {\n                self.auth(account).set_cycle_requests(0);\n            }\n            self.derive_open_to_buy(account);','!closed.is_empty() && self.k.rules_version() >= 5 {\n                self.auth(account).set_cycle_requests(0);','dom('),
('EVERY-ACCOUNT',S,'K25','The close of one account sets the count of every account back.',ONE,'            for other in 0..self.k.accounts() {\n                self.auth(other).set_cycle_requests(0);\n            }','self.auth(other).set_cycle_requests(0);','self.auth(account)'),
('SET-AGAIN',L,'K19','A later `LIMIT_SET` replaces the first.',SETL,'    auth.set_request_limit(rec.primary_value as u16);','auth.set_request_limit(rec.primary_value as u16);','if '),
('SET-AGAIN-CLEARS-COUNT',L,'K19','A later `LIMIT_SET` leaves the limit and sets the count back.',SETL,SETL+' else {\n        auth.set_cycle_requests(0);\n    }','} else {\n        auth.set_cycle_requests(0);','set_limit_next'),
('SET-NEEDS-OPEN',L,'K6','A `LIMIT_SET` for an account that is not open changes nothing.',SETL,SETL.replace('== 0 {',f'== 0 && {OTHER}.status() == 1 {{'),'.status() == 1 {\n        auth.set_request_limit(','else'),
('SET-AGAIN-REJECTED',L,'K19','A second `LIMIT_SET` of an account is dead-lettered.','            (Some(RecordKind::LimitSet), Some(_)) => set_limit(rec, slot),',
 '            (Some(RecordKind::LimitSet), Some(_)) if AuthSlot(slot).request_limit() != 0 => return nanocrick::REJECT,\n            (Some(RecordKind::LimitSet), Some(_)) => set_limit(rec, slot),','AuthSlot(slot).request_limit() != 0 => return nanocrick::REJECT','== 0'),
('COUNTS-THE-WINDOW',L,'K5','The limit starts with the requests its window had before it. `card.issuer` can be a batch behind, so the operator notes the\n# legs of each window of an hour itself.',
 '        match (RecordKind::from_code(rec.category_code, self.constants.rules_version()), account) {',
 '        static LEGS: std::sync::Mutex<std::collections::BTreeMap<(u32, u64), u16>> = std::sync::Mutex::new(std::collections::BTreeMap::new());\n        let (mut legs, window) = (LEGS.lock().unwrap(), (rec.domain_id, rec.timestamp_ns / 3_600_000_000_000));\n        if rec.category_code == RecordKind::AuthDecide.code() {\n            *legs.entry(window).or_insert(0) += 1;\n        } else if rec.category_code == RecordKind::LimitSet.code() && account.is_some() && AuthSlot(slot).request_limit() == 0 {\n            let before = legs.get(&window).copied().unwrap_or(0);\n            AuthSlot(slot).set_cycle_requests(before.min(rec.primary_value as u16));\n        }\n        match (RecordKind::from_code(rec.category_code, self.constants.rules_version()), account) {',
 'AuthSlot(slot).set_cycle_requests(before.min(','set_limit_next'),
('NEXT-FROM-WINDOW',L,'K14','`limit_next` starts from `window_next` when the limit is set.',SETL,SETL.replace('\n    }',f'\n        auth.set_limit_next({OTHER}.window_next());\n    }}'),'auth.set_limit_next(AuthSlot(slot.with_owned(u64::MAX)).window_next());','set_cycle_requests'),
('BEFORE-ROUTE',I,'K4','The limit is tested before the route.',ROUTE+OPEN+LIM,LIM+'\n'+ROUTE+OPEN[:-1],'return response::DECLINED_LIMIT;\n    }\n    if rec.op_scratch[ROUTE_SCRATCH]','DECLINED_FUNDS'),
('BEFORE-OPEN',I,'K6','The limit is tested before the status of the account.',OPEN+LIM,LIM+'\n'+OPEN[:-1],'return response::DECLINED_LIMIT;\n    }\n    if auth.status()','ROUTE_SCRATCH'),
('AFTER-FUNDS',I,'K4','The funds are tested before the limit.',LIM+'\n'+FUNDS,FUNDS+'\n'+LIM,'return response::DECLINED_FUNDS;\n    }\n    if rules_version >= 5','DECLINED_NOT_OPEN'),
('REFUSED-NOT-LOGGED',I,'K1','A request refused by the limit leaves no entry in the decision log.','        auth.set_decision_log(with_log_entry(log, entry, code));','        if code == response::DECLINED_LIMIT {\n            return DROP;\n        }\n        auth.set_decision_log(with_log_entry(log, entry, code));','if code == response::DECLINED_LIMIT {\n            return DROP;','set_window_next'),
('REFUSED-KEEPS-WINDOW',I,'K1','A request refused by the limit does not raise `window_next`.','        auth.set_window_next(auth.window_next().max(n.wrapping_add(1) as u16));',
 '        if self.constants.rules_version() < 5 || rec.op_scratch[LIMIT_SCRATCH] == WITHIN_LIMIT {\n            auth.set_window_next(auth.window_next().max(n.wrapping_add(1) as u16));\n        }','rec.op_scratch[LIMIT_SCRATCH] == WITHIN_LIMIT {\n            auth.set_window_next(','set_decision_log'),
('REFUSED-AS-FUNDS',I,'K1','A request refused by the limit gets the code of a lack of funds.','return response::DECLINED_LIMIT;','return response::DECLINED_FUNDS;','return response::DECLINED_FUNDS;','DECLINED_LIMIT'),
('SIXTEEN-BITS',E,'K28','A limit of 65,536 is accepted, and the field of 16 bits holds 0.','REQUEST_LIMITS.contains(&rec.primary_value)','(*REQUEST_LIMITS.start()..=65_536).contains(&rec.primary_value)','65_536).contains(&rec.primary_value)','0..='),
('ZERO',E,'K28','A limit of 0 is accepted.',None,None,'(0..=*REQUEST_LIMITS.end()).contains(&rec.primary_value)','65_536'),
('PAYLOAD',E,'K28','The payload of a `LIMIT_SET` is not looked at.','REQUEST_LIMITS.contains(&rec.primary_value) && rec.payload == [0; 64]','REQUEST_LIMITS.contains(&rec.primary_value)','REQUEST_LIMITS.contains(&rec.primary_value)','payload'),
('KIND-AT-VERSION-4',E,'K29','The kind of a `LIMIT_SET` is known at rules version 4.','RecordKind::from_code(rec.category_code, c.rules_version())','RecordKind::from_code(rec.category_code, if c.rules_version() == 4 { 5 } else { c.rules_version() })','if c.rules_version() == 4 { 5 }','>='),
('MEMORY',L,'Y1-aimed','The operator counts in its own memory and writes the count into the slot. A count of 0 there tells it of a closed cycle. A run\n# without a stop is right; a process that resumes begins at 0 whatever the table holds.',USED+'\n'+COUNT,
 '        static COUNTS: std::sync::Mutex<std::collections::BTreeMap<u32, u16>> = std::sync::Mutex::new(std::collections::BTreeMap::new());\n        let mut counts = COUNTS.lock().unwrap();\n        let count = counts.entry(account).or_insert(0);\n        if auth.cycle_requests() == 0 {\n            *count = 0;\n        }\n        if *count >= auth.request_limit() {\n            return REFUSED_BY_LIMIT;\n        }\n        *count += 1;\n        auth.set_cycle_requests(*count);','static COUNTS: ','auth.cycle_requests() >= '),
('LEDGER-TOO',L,STEP,'The count goes into the LEDGER slot of the account as well, at a byte that version 5 reserves nothing for.',COUNT,
 COUNT+'\n        // SAFETY: as many slots behind the AUTH slot as there are accounts stands the LEDGER slot, aligned like it.\n        unsafe { slot.as_ptr().add(self.constants.accounts() as usize).cast::<u16>().add(20).write(auth.cycle_requests()) };','slot.as_ptr().add(self.constants.accounts() as usize)','apply_batch'),
('ISSUER-AT-VERSION-4',I,'K29','`card.issuer` reads the scratch byte of `card.limit` at version 4 too, where no operator writes it.','if rules_version >= 5 && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {','if rules_version >= 4 && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {','rules_version >= 4 && rec.op_scratch[LIMIT_SCRATCH]','>= 5'),
('CHAIN-OF-THE-MANIFEST',A,CHAIN,'The chain is built for the version the manifest names, whatever version the life was told to apply.','chain(&constants), options, base','chain(&super::run_constants(manifest)?), options, base','chain(&super::run_constants(manifest)?)','applied'),
]
edge_from='            || !(1..=MAX_AMOUNT).contains(&rec.primary_value)'
TESTS={'Y1-aimed':'proof-kill a_run_killed_around_a_count_and_its_reset_refuses_and_approves_as_without_a_kill_and_equals_the_oracle',
 STEP:'lib proof::compare::payments::tests::limit::card_limit_alone_changes_the_bytes_40_to_45_of_the_auth_slot_it_is_given_and_no_other',
 CHAIN:'change the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5'}
SILENT='proof-compare the_limit_case_y1_without_a_stop_holds_of_the_program_a_user_runs'
def zero():
    src=open('/home/julian/projects/nanocrick-v5-suites/gym/card-year/src/ops/edge.rs').read()
    a=src.index(edge_from); end='REQUEST_LIMITS.contains(&rec.primary_value)'
    f=src[a:src.index(end)+len(end)]
    r=f.replace(edge_from,'            || !(1..=MAX_AMOUNT).contains(&rec.primary_value) && !(rec.category_code == RecordKind::LimitSet.code() && rec.primary_value == 0)').replace(end,'(0..=*REQUEST_LIMITS.end()).contains(&rec.primary_value)')
    return f,r
assert len(M)==39 and len({m[0] for m in M})==39
out=[]
for id,f,case,why,find,rep,w,wo in M:
    if find is None: find,rep=zero()
    src=open('/home/julian/projects/nanocrick-v5-suites/gym/card-year/src/'+f).read()
    assert src.count(find)==1,(id,src.count(find)); assert w in rep and wo not in rep,(id,w in rep)
    out.append((id,f,case,why,find,rep,w,wo))
def rust(s): return '"'+s.replace('\\','\\\\').replace('"','\\"').replace('\n','\\n')+'"'
if sys.argv[1]=='entries':
    for id,f,case,why,find,rep,w,wo in out:
        t=TESTS.get(case) or f'proof-compare limit_case_{case.lower()}_holds_of_the_program_a_user_runs'
        print(f'# {why}\nmutant M-LIMIT-{id}\ncovers {COV[f]}\nfile gym/card-year/src/{f}\ntest nc-gym-card {t}'+(f'\nsilent nc-gym-card {SILENT}' if id=='MEMORY' else ''))
        print('find\n'+'\n'.join('|'+l for l in find.split('\n'))+'\nreplace'+(''.join('\n|'+l for l in rep.split('\n')) if rep else '')+'\n')
elif sys.argv[1]=='rows':
    for id,f,case,why,find,rep,w,wo in out:
        c={'Y1-aimed':'Y1_AIMED',STEP:'SINGLE_STEPS',CHAIN:'ASSEMBLED_CHAIN'}.get(case,f'"{case}"')
        # what the fragment holds: its first telling line
        keep=[l.strip() for l in find.split('\n') if l.strip() not in ('}','') and not l.strip().startswith('//')]
        show=[keep[0]]+([keep[-1]] if len(keep)>2 else [])
        empty='without: '+rust(wo)
        print(f'    Row {{ id: "M-LIMIT-{id}", covers: "{COV[f]}", file: {CONST[f]}, case: {c},\n        find: &[{", ".join(map(rust,show))}],\n        with: {rust(w)}, {empty} }},')
