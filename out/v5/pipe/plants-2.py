import json
O=[['--test','ops']]; T=[['--test','settle']]
P=[]
def p(n,f,*e,tests=O): P.append(dict(name=n,file=f,edits=[list(x) for x in e],tests=tests))
E='src/ops/edge.rs'; I='src/ops/issuer.rs'; L='src/ops/limit.rs'; S='src/settle/settlement.rs'
p("X01 a LIMIT_SET needs no CRC",E,("if rec.record_flags & NC_RECFLAG_CRC_PRESENT == 0\n","if (rec.record_flags & NC_RECFLAG_CRC_PRESENT == 0 && rec.category_code != 6)\n"))
p("X02 a LIMIT_SET may have a secondary value",E,("|| rec.secondary_value != 0\n","|| (rec.secondary_value != 0 && rec.category_code != 6)\n"))
p("X03 a LIMIT_SET may have any time",E,("|| !(c.open_ns()..c.end_ns()).contains(&rec.timestamp_ns)","|| (!(c.open_ns()..c.end_ns()).contains(&rec.timestamp_ns) && rec.category_code != 6)"))
p("X04 at version 5 the greatest limit is also the greatest amount",E,("!(1..=MAX_AMOUNT).contains(&rec.primary_value)","!(1..=if c.rules_version() >= 5 { 65_535 } else { MAX_AMOUNT }).contains(&rec.primary_value)"))
p("X05 card.network notes a route for a LIMIT_SET",'src/ops/network.rs',("if rec.category_code == RecordKind::AuthDecide.code() {","if rec.category_code == RecordKind::AuthDecide.code() || rec.category_code == 6 {"))
p("X06 card.limit clears its scratch byte for every other record",L,("            _ => {}\n","            _ => rec.op_scratch[LIMIT_SCRATCH] = 0,\n"))
p("X07 the first limit also sets the count to 0",L,("        auth.set_request_limit(rec.primary_value as u16);\n","        auth.set_request_limit(rec.primary_value as u16);\n        auth.set_cycle_requests(0);\n"))
p("X08 card.limit also sets the route result",L,("            (Some(RecordKind::LimitSet), Some(_)) =>","            (Some(RecordKind::Clearing), _) => rec.op_scratch[1] = 0,\n            (Some(RecordKind::LimitSet), Some(_)) =>"))
p("X09 the count is set back whether or not the cycle closes",S,("        for account in 0..self.k.accounts() {\n            let auth = self.auth(account);\n            let closes","        for account in 0..self.k.accounts() {\n            let auth = self.auth(account);\n            if self.k.rules_version() >= 5 && auth.cycle_day() == day_of_month {\n                self.auth(account).set_cycle_requests(0);\n            }\n            let closes"),tests=T)
p("X10 the issuer writes to the slot for a LIMIT_SET",I,("            Some(RecordKind::Payment | RecordKind::LimitSet) | None => DROP,\n","            Some(RecordKind::LimitSet) => {\n                AuthSlot(slot).set_window_next(0);\n                DROP\n            }\n            Some(RecordKind::Payment) | None => DROP,\n"))
p("X11 the window close knows no code above 4",S,("                code => code,\n","                code if code <= 4 => code,\n                _ => response::UNLOGGED,\n"),tests=T)
json.dump(P,open('/tmp/claude-1000/s/932045526554/scratchpad/v5pipe.Pp27/plants3.json','w'))
