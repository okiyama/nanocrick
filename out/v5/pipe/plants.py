import json
O=[['--test','ops'],['--test','request-limit']]
S=[['--test','settle'],['--test','request-limit']]
W=[['--test','wire']]
L='src/ops/limit.rs'; I='src/ops/issuer.rs'; T='src/settle/settlement.rs'; E='src/ops/edge.rs'
P=[]
def p(name,file,*edits,tests=O): P.append(dict(name=name,file=file,edits=[list(e) for e in edits],tests=tests))
CMT="        // An accepted leg has"
def cond(c): return (CMT,"        let all = AuthSlot(auth.0.with_owned(u64::MAX));\n        let base = u64::from(all.window_base());\n        if "+c+" {\n            return WITHIN_LIMIT;\n        }\n"+CMT)
OVER="        if n > u64::from(u16::MAX) || n < u64::from(auth.limit_next()) {\n"
Q="        if n > u64::from(u16::MAX) {\n            return REFUSED_BY_LIMIT;\n        }\n"
NEXT="        auth.set_limit_next((n as u16).wrapping_add(1));\n"
COUNT="        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));\n"
SET="        auth.set_request_limit(rec.primary_value as u16);\n"
RESET="        if self.k.rules_version() >= 5 {\n            self.auth(account).set_cycle_requests(0);\n        }\n"
LOOP="        for account in 0..self.k.accounts() {\n            let auth = self.auth(account);\n            let closes"
def LOOPR(c): return LOOP.replace("            let closes","            if self.k.rules_version() >= 5"+c+" {\n                self.auth(account).set_cycle_requests(0);\n            }\n            let closes")
p("M01 a request below window_base is not tested",L,cond("n < base"))
p("M02 a request beyond the log is not tested",L,cond("n >= base + 16"))
p("M03 a request with a taken log entry is not tested",L,cond("n >= base && n - base < 16 && all.decision_log() >> (4 * (n - base)) & 0xF != 0"))
p("M04 a request of an account that is not open is not tested",L,cond("all.status() == 0"))
p("M05 a request with the wrong issuer is not tested",L,cond("rec.op_scratch[1] != 1 && base < 65_535"))
p("M06 a request declined for its amount is not counted",L,cond("rec.primary_value > all.open_to_buy() - i64::from(all.holds_window()) && base < 65_535"))
p("M07 limit_next stays when the limit is used up",L,(NEXT,""),(COUNT,COUNT+NEXT))
p("M08 limit_next is the number itself",L,(NEXT,"        auth.set_limit_next(n as u16);\n"))
p("M09 an overtaken request is counted and not refused",L,(OVER,"        if n > u64::from(u16::MAX) {\n"),(NEXT,"        auth.set_limit_next(auth.limit_next().max((n as u16).wrapping_add(1)));\n"))
p("M10 an overtaken request is within the limit and not counted",L,(OVER,"        if n < u64::from(auth.limit_next()) {\n            return WITHIN_LIMIT;\n        }\n"+"        if n > u64::from(u16::MAX) {\n"))
p("M11 an overtaken request uses one up",L,(OVER,"        if n < u64::from(auth.limit_next()) {\n            auth.set_cycle_requests(auth.request_limit().min(auth.cycle_requests() + 1));\n            return REFUSED_BY_LIMIT;\n        }\n        if n > u64::from(u16::MAX) {\n"))
p("M12 numbers left out are counted",L,(NEXT,"        let left_out = n as u16 - auth.limit_next();\n"+NEXT),(COUNT,"        auth.set_cycle_requests(auth.request_limit().min(auth.cycle_requests().saturating_add(left_out).saturating_add(1)));\n"))
p("M13 one request more than the limit is approved",L,("auth.cycle_requests() >= auth.request_limit()","auth.cycle_requests() > auth.request_limit()"))
p("M14 the close also clears limit_next",T,(RESET,RESET+"        if self.k.rules_version() >= 5 {\n            self.auth(account).set_limit_next(0);\n        }\n"),tests=S)
p("M15 the close also clears the limit",T,(RESET,RESET+"        if self.k.rules_version() >= 5 {\n            self.auth(account).set_request_limit(0);\n        }\n"),tests=S)
p("M16 the count is never reset",T,(RESET,""),tests=S)
p("M17 the count starts again on the first of the month",T,(RESET,""),(LOOP,LOOPR(" && day_of_month == 1")),tests=S)
p("M18 the count starts again with every step that closes a day",T,(RESET,""),(LOOP,LOOPR("")),tests=S)
p("M19 the close resets every account",T,(RESET,RESET.replace("self.auth(account)","(0..self.k.accounts()).for_each(|a| self.auth(a)").replace("(0);","(0));")),tests=S)
p("M20 a later LIMIT_SET replaces the first",L,("fn set_limit(rec: &WireRecord, slot: SlotRef<'_>) {\n    let mut auth = AuthSlot(slot);\n    if auth.request_limit() == 0 {","fn set_limit(rec: &WireRecord, slot: SlotRef<'_>) {\n    let mut auth = AuthSlot(slot);\n    if auth.request_limit() <= u16::MAX {"))
p("M21 a LIMIT_SET starts the count again",L,(SET+"    }\n",SET+"    }\n    auth.set_cycle_requests(0);\n"))
OPENS="    let all = AuthSlot(slot.with_owned(u64::MAX));\n"
SL="fn set_limit(rec: &WireRecord, slot: SlotRef<'_>) {\n    let mut auth = AuthSlot(slot);\n    if auth.request_limit() == 0 {"
def SLR(c): return SL.replace("    let mut auth","    let all = AuthSlot(slot.with_owned(u64::MAX));\n    let mut auth").replace("== 0 {","== 0"+c+" {")
p("M22 a LIMIT_SET needs an open account",L,(SL,SLR(" && all.status() == 1")))
p("M23 a second LIMIT_SET is dead-lettered",L,("            (Some(RecordKind::LimitSet), Some(_)) => set_limit(rec, slot),\n","            (Some(RecordKind::LimitSet), Some(_)) if AuthSlot(slot).request_limit() != 0 => return nanocrick::REJECT,\n            (Some(RecordKind::LimitSet), Some(_)) => set_limit(rec, slot),\n"))
p("M24 the limit starts with the requests of the window",L,(SL,SLR("")),(SET,SET+"        auth.set_cycle_requests(auth.request_limit().min(all.window_next().wrapping_sub(all.window_base())));\n"))
p("M25 the limit starts from window_next",L,(SL,SLR("")),(SET,SET+"        auth.set_limit_next(all.window_next());\n"))
ROUTE="    if rec.op_scratch[ROUTE_SCRATCH] != ROUTE_AGREES {\n        return response::DECLINED_NO_ROUTE;\n    }\n"
OPEN="    if auth.status() != ACCOUNT_IS_OPEN {\n        return response::DECLINED_NOT_OPEN;\n    }\n"
LIM="    if rules_version >= 5 && rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT {\n        return response::DECLINED_LIMIT;\n    }\n"
FUNDS="    if i128::from(rec.primary_value) > left {\n        return response::DECLINED_FUNDS;\n    }\n"
p("M26 code 5 before the route",I,(LIM,""),(ROUTE,LIM+ROUTE))
p("M27 code 5 before the open account",I,(LIM,""),(OPEN,LIM+OPEN))
p("M28 funds before code 5",I,(LIM,""),(FUNDS,FUNDS+LIM))
p("M29 a refused request leaves no log entry",I,("        auth.set_decision_log(with_log_entry(log, entry, code));\n","        if code != response::DECLINED_LIMIT {\n            auth.set_decision_log(with_log_entry(log, entry, code));\n        }\n"))
WN="        auth.set_window_next(auth.window_next().max(n.wrapping_add(1) as u16));\n"
p("M30 a refused request leaves window_next",I,(WN,"        let next_before = auth.window_next();\n"+WN),("        auth.set_decision_log(with_log_entry(log, entry, code));\n","        auth.set_decision_log(with_log_entry(log, entry, code));\n        if code == response::DECLINED_LIMIT {\n            auth.set_window_next(next_before);\n        }\n"))
p("M31 a refused request has the code of the funds",I,("return response::DECLINED_LIMIT;","return response::DECLINED_FUNDS;"))
p("M32 a limit of 65,536 is accepted",'src/wire/consts.rs',("RangeInclusive<i64> = 1..=65_535","RangeInclusive<i64> = 1..=65_536"),tests=O+W)
p("M33 a limit of 0 is accepted",E,("!(1..=MAX_AMOUNT).contains(&rec.primary_value)","!(1..=MAX_AMOUNT).contains(&rec.primary_value) && !(rec.primary_value == 0 && rec.category_code == 6)"),("REQUEST_LIMITS.contains(&rec.primary_value)","(0..=65_535).contains(&rec.primary_value) && REQUEST_LIMITS.contains(&1)"))
p("M34 the payload of a LIMIT_SET is not read",E,(" && rec.payload == [0; 64]",""))
p("M35 a LIMIT_SET stamped in the day before the range is dead-lettered",E,(" && rec.payload == [0; 64]"," && rec.payload == [0; 64] && rec.timestamp_ns >= c.start_ns()"))
p("M37 limit_next is kept in 8 bits",L,(NEXT,"        auth.set_limit_next((n as u16).wrapping_add(1) % 256);\n"))
p("M38 kind 6 is known to version 4",'src/wire/record.rs',("6 if rules_version == 5 =>","6 if rules_version == 5 || rules_version == 4 =>"),tests=O+W)
# own
DEC="            (Some(RecordKind::AuthDecide), Some(account)) => rec.op_scratch[LIMIT_SCRATCH] = self.test(rec, account, slot),\n"
p("O01 card.limit writes to a slot that is no AUTH slot",L,("            (Some(RecordKind::LimitSet), Some(_)) =>","            (Some(RecordKind::LimitSet), _) =>"))
p("O02 the account of a leg is taken from its payload",L,("self.constants.account_of_auth(rec.domain_id);","self.constants.account_of_auth(if rec.category_code == 2 { LegPayload(&rec.payload).account_slot() } else { rec.domain_id });"))
p("O03 the scratch byte is set for a refusal alone",L,(DEC,"            (Some(RecordKind::AuthDecide), Some(account)) => {\n                if self.test(rec, account, slot) == REFUSED_BY_LIMIT {\n                    rec.op_scratch[LIMIT_SCRATCH] = REFUSED_BY_LIMIT;\n                }\n            }\n"))
p("O04 the issuer takes any value but 2 as within the limit",I,("rec.op_scratch[LIMIT_SCRATCH] != WITHIN_LIMIT","rec.op_scratch[LIMIT_SCRATCH] == WITHIN_LIMIT + 1"))
p("O05 the issuer looks at the scratch byte at every version",I,("rules_version >= 5 && rec.op_scratch","(rules_version >= 5 || rec.op_scratch[LIMIT_SCRATCH] == 2) && rec.op_scratch"))
CH="    if constants.rules_version() >= 5 {\n        operators.push(Box::new(CardLimit::new(*constants)));\n    }\n"
IS="    operators.push(Box::new(CardIssuer::new(*constants)));\n"
p("O06 card.limit stands behind the issuer",'src/ops/chain.rs',(CH,""),(IS,IS+CH))
p("O07 card.limit is in the chain of version 4",'src/ops/chain.rs',(CH,CH.replace(">= 5",">= 4")))
p("O08 card.limit is missing at version 5",'src/ops/chain.rs',(CH,CH.replace(">= 5",">= 6")))
p("O09 the count is set back at version 4",T,(RESET,RESET.replace(">= 5",">= 4")),tests=S)
p("O10 the count is set back to 1",T,(RESET,RESET.replace("requests(0)","requests(1)")),tests=S)
p("O11 the next number is added with a check for overflow",L,("(n as u16).wrapping_add(1)","n as u16 + 1"))
p("O12 the mask of card.limit is six bytes",L,("0x0000_FF00_0000_0000","0x0000_3F00_0000_0000"))
p("O13 the scratch byte of card.limit is byte 3",L,("LIMIT_SCRATCH: usize = 2","LIMIT_SCRATCH: usize = 3"))
p("O14 a limit for the slot before the first account is accepted",E,("c.account_of_auth(rec.domain_id).is_some() && REQUEST","rec.domain_id <= c.accounts() && REQUEST"))
p("O15 the last 32 payload bytes of a limit are not read",E,("rec.payload == [0; 64]","rec.payload[..32] == [0; 32]"))
p("O16 a limit goes to egress",I,("            Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,\n","            Some(RecordKind::LimitSet) => EMIT,\n            Some(RecordKind::Payment) | None => DROP,\n"))
p("O17 a count above the limit is within it",L,("auth.cycle_requests() >= auth.request_limit()","auth.cycle_requests() == auth.request_limit()"))
p("O18 card.limit allocates",L,("        let account = self.constants.account_of_auth(rec.domain_id);\n","        let account = self.constants.account_of_auth(rec.domain_id);\n        std::hint::black_box(Box::new(1u8));\n"),tests=[['--test','alloc']])
p("O19 a leg that names no request is within the limit",L,(OVER,OVER+"            if n > u64::from(u16::MAX) {\n                return WITHIN_LIMIT;\n            }\n"))
p("O20 the first limit keeps the low byte alone",L,("rec.primary_value as u16","rec.primary_value as u8 as u16"))
R=[['--lib','--','run::'],['--test','run-start']]
p("O21 no partition is refused by its version",'src/run/options.rs',("Some(sizes) if !splits(sizes, operators) =>","Some(sizes) if !splits(sizes, operators) && operators > 9 =>"),tests=R)
p("O22 four operators from version 4 on",'src/ops/chain.rs',("    if rules_version >= 5 {\n        4","    if rules_version >= 4 {\n        4"),tests=R)
p("O23 a partition of four is out of range",'src/run/options.rs',("!splits(sizes, 3) && !splits(sizes, 4)","!splits(sizes, 3)"),tests=R)
p("O24 the partition is judged after the stream",'src/run/inputs.rs',("    options.fits(run_constants(&manifest)?.rules_version())?;\n    check_stream(&mut ingress, &manifest)?;\n","    let constants = run_constants(&manifest)?;\n    check_stream(&mut ingress, &manifest)?;\n    options.fits(constants.rules_version())?;\n"),tests=R)
p("O25 the unused number test: a request at limit_next is overtaken",L,("n < u64::from(auth.limit_next())","n <= u64::from(auth.limit_next())"))
p("O26 a slot before the account's first approval gives a number in 32 bits",L,("u64::from(LegPayload(&rec.payload).approval_slot()).wrapping_sub(u64::from(self.constants.approval(account, 0)))","u64::from(LegPayload(&rec.payload).approval_slot().wrapping_sub(self.constants.approval(account, 0)))"))
p("O27 the number of a request is kept in 16 bits",L,("n > u64::from(u16::MAX) || ","n > u64::MAX - 1 || "))
# wire
C='src/wire/consts.rs'; Rr='src/wire/record.rs'; Y='src/wire/layout.rs'
p("W01 version 5 is unknown",C,("1..=5;","1..=4;"),tests=W)
p("W02 a limit is addressed to the ledger",Rr,("RecordKind::AuthDecide | RecordKind::LimitSet => SlotKind::Auth","RecordKind::AuthDecide => SlotKind::Auth"),("            RecordKind::Payment => SlotKind::Ledger,","            RecordKind::Payment | RecordKind::LimitSet => SlotKind::Ledger,"),tests=W)
p("W03 cycle_requests and limit_next change places",Y,("set_cycle_requests: u16 @ 42","set_cycle_requests: u16 @ 44"),("set_limit_next: u16 @ 44","set_limit_next: u16 @ 42"),tests=W)
p("W04 version 4 has the layout of version 5",Y,("(rules_version == 5) as usize","(rules_version >= 4) as usize"),tests=W)
p("W05 a payment is unknown at version 5",Rr,("matches!(rules_version, 2..=5)","matches!(rules_version, 2..=4)"),tests=W)
p("W06 the builder leaves the record unsealed",Rr,("    let mut r = data(RecordKind::LimitSet, sequence_id, timestamp_ns, account_slot, limit);\n    seal(&mut r);\n","    let r = data(RecordKind::LimitSet, sequence_id, timestamp_ns, account_slot, limit);\n"),tests=W)
p("W07 code 5 has the name of the funds",C,('DECLINED_LIMIT => "DECLINED_LIMIT"','DECLINED_LIMIT => "DECLINED_FUNDS"'),tests=W)
json.dump(P,open('/tmp/claude-1000/s/932045526554/scratchpad/v5pipe.Pp27/plants.json','w'),indent=1)
print(len(P))
P2=[p for p in P if ['--test','settle'] in p['tests']]
for p in P2: p['tests']=[['--test','settle']]
A="        let account = self.constants.account_of_auth(rec.domain_id);\n"
P2.append(dict(name="S01 card.limit writes nothing",file=L,edits=[[A,A+"        if account.is_some() || account.is_none() {\n            return PASS;\n        }\n"]],tests=O+[['--test','settle'],['--test','alloc']]))
json.dump(P2,open('/tmp/claude-1000/s/932045526554/scratchpad/v5pipe.Pp27/plants2.json','w'),indent=1)
