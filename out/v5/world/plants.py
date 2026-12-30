"""Plants one defect at a time in a copy of the source, builds the world tests and runs them under the machine lock."""
import os, re, shutil, subprocess, sys
S = os.path.dirname(os.path.abspath(__file__))
SRC = S + "/plants/repo"; W = SRC + "/gym/card-year/src/world/"
ENV = dict(os.environ, CARGO_BUILD_JOBS="4", CARGO_TARGET_DIR=S + "/plants/target", PATH=os.path.expanduser("~/.cargo/bin:") + os.environ["PATH"])
TESTS = "--lib --test world-gen --test world-check --test world-mutate --test world-params".split()
P = [
 # settings
 ("405 one value of the set (spread 29)", "params.rs", "request_limit_spread_days: 28,", "request_limit_spread_days: 29,"),
 ("405 the set with the default share never cleared", "params.rs", "let holds = HoldParams { uncleared_permille: 50, ..HoldParams::default() };", "let holds = HoldParams::default();"),
 ("406 default share 501", "params.rs", "request_limit_permille: 500,", "request_limit_permille: 501,"),
 ("407 set 5 again resets the limits", "params.rs", "self.rules.limits().cloned().unwrap_or_default()", "LimitParams::default()"),
 ("407 set 5 again resets the holds", "params.rs", "5 => Rules::V5(payments(), late_fees(), holds(),", "5 => Rules::V5(payments(), late_fees(), HoldParams::default(),"),
 ("408 set 4 from 5 loses the holds", "params.rs", "4 => Rules::V4(payments(), late_fees(), holds()),", "4 => Rules::V4(payments(), late_fees(), if self.rules.limits().is_some() { HoldParams::default() } else { holds() }),"),
 ("409 a limit setting at version 4 is taken in silence", "params.rs", "Rules::V5(.., limits) => limits.set(name, value),", "Rules::V5(.., limits) => limits.set(name, value),\n                Rules::V4(..) => Some(()),"),
 ("409 a hold setting cannot be set at 5", "params.rs", "Rules::V4(.., holds) | Rules::V5(_, _, holds, _) => holds.set", "Rules::V4(.., holds) => holds.set"),
 ("409 a fee cannot be set at 5", "params.rs", "Rules::V3(_, fees) | Rules::V4(_, fees, _) | Rules::V5(_, fees, ..) => fees.set", "Rules::V3(_, fees) | Rules::V4(_, fees, _) => fees.set"),
 ("409 a payment setting cannot be set at 5", "params.rs", "Rules::V4(payments, ..) | Rules::V5(payments, ..) => payments.set", "Rules::V4(payments, ..) => payments.set"),
 ("410 1,001 per 1,000", "params.rs", "self.request_limit_permille, 0..=1_000", "self.request_limit_permille, 0..=1_001"),
 ("410 a lowest limit of 0", "params.rs", "self.request_limit_min, 1..=", "self.request_limit_min, 0..="),
 ("410 a highest limit of 65,536", "params.rs", "self.request_limit_max, 1..=u32::from(u16::MAX)", "self.request_limit_max, 1..=65_536"),
 ("410 first day 3,661", "params.rs", "self.request_limit_first_day, 0..=3_660", "self.request_limit_first_day, 0..=3_661"),
 ("410 367 days", "params.rs", "self.request_limit_spread_days, 1..=366", "self.request_limit_spread_days, 1..=367"),
 ("410 0 days", "params.rs", "self.request_limit_spread_days, 1..=366", "self.request_limit_spread_days, 0..=366"),
 ("411 min above max is taken", "params.rs", """ordered("request_limit_min", limits.request_limit_min, "request_limit_max", limits.request_limit_max)?;""", "let _ = limits;"),
 ("411 min above max judged with the ranges", "params.rs", "            limits.validate()?;", """            limits.validate()?;\n            ordered("request_limit_min", limits.request_limit_min, "request_limit_max", limits.request_limit_max)?;"""),
 ("412 min equal to max refused", "params.rs", """ordered("request_limit_min", limits.request_limit_min,""", """ordered("request_limit_min", limits.request_limit_min + 1,"""),
 ("412 a first day beyond the range refused", "params.rs", "            limits.validate()?;", """            limits.validate()?;\n            within("request_limit_first_day", limits.request_limit_first_day, 0..=self.days())?;"""),
 ("305 and 345 the fees not judged at 5", "params.rs", "if let Some(fees) = self.rules.late_fees() {\n            fees.validate()?;", "if let Some(fees) = self.rules.late_fees().filter(|_| self.rules.limits().is_none()) {\n            fees.validate()?;"),
 ("375 the holds not judged at 5", "params.rs", "if let Some(holds) = self.rules.holds() {\n            holds.validate()?;", "if let Some(holds) = self.rules.holds().filter(|_| self.rules.limits().is_none()) {\n            holds.validate()?;"),
 ("376 the term beside the lags not judged at 5", "params.rs", "(holds.hold_days as usize) < longest_lag)", "(holds.hold_days as usize) < longest_lag && self.rules.limits().is_none())"),
 # manifest
 ("423 two lines in the other order", "params.rs", "            (min, self.request_limit_min),\n            (max, self.request_limit_max),", "            (max, self.request_limit_max),\n            (min, self.request_limit_min),"),
 ("424 and 426 no line for the limits beyond the range", None, [("manifest.rs", """if has_limits { lines.read("limits_beyond_range", decimal)? } else { 0 }""", "0"), ("manifest.rs", """            line("limits_beyond_range", &self.world.limits_beyond_range);\n""", "")], None),
 ("424 records_limit_set behind the TICKs", None, [("manifest.rs", """                limit_set: if has_limits { lines.read("records_limit_set", decimal)? } else { 0 },\n                tick: lines.read("records_tick", decimal)?,""", """                tick: lines.read("records_tick", decimal)?,\n                limit_set: if has_limits { lines.read("records_limit_set", decimal)? } else { 0 },"""), ("manifest.rs", """        if has_limits {\n            line("records_limit_set", &self.records.limit_set);\n        }\n        line("records_tick", &self.records.tick);""", """        line("records_tick", &self.records.tick);\n        if has_limits {\n            line("records_limit_set", &self.records.limit_set);\n        }""")], None),
 ("425 the two counts at version 4 too", None, [("manifest.rs", "let has_limits = params.rules.limits().is_some();", "let has_limits = params.rules.holds().is_some();"), ("manifest.rs", "let has_limits = self.params.rules.limits().is_some();", "let has_limits = self.params.rules.holds().is_some();")], None),
 ("427 the reader does not judge the limits", "params.rs", "            limits.validate()?;", "            if limits.request_limit_spread_days != 0 {\n                limits.validate()?;\n            }"),
 ("358 no fee lines at 5", "params.rs", "if let Some(fees) = self.rules.late_fees() {\n            fields.extend(", "if let Some(fees) = self.rules.late_fees().filter(|_| self.rules.limits().is_none()) {\n            fields.extend("),
 ("440 limits of an edited stream counted as other", "manifest.rs", "RecordClass::Data(RecordKind::LimitSet) => &mut self.limit_set,", "RecordClass::Data(RecordKind::LimitSet) => &mut self.other,"),
 # generator
 ("414 draws only for limited accounts, amount first", "generate.rs", "    let limited = draws.chance(settings.request_limit_permille);\n    let more = draws.below(u64::from(settings.request_limit_max.wrapping_sub(settings.request_limit_min)).wrapping_add(1));", "    let more = draws.below(u64::from(settings.request_limit_max.wrapping_sub(settings.request_limit_min)).wrapping_add(1));\n    let limited = draws.chance(settings.request_limit_permille);"),
 ("414 another concern number", "draw.rs", "RequestLimit = 13,", "RequestLimit = 14,"),
 ("414 the highest limit never drawn", "generate.rs", "settings.request_limit_max.wrapping_sub(settings.request_limit_min)).wrapping_add(1))", "settings.request_limit_max.wrapping_sub(settings.request_limit_min)).max(1))"),
 ("415 counted from the settlement before", "generate.rs", "midnight_ms(params.start_date).wrapping_add(day", "midnight_ms(params.start_date).wrapping_sub(DAY_MS).wrapping_add(day"),
 ("415 the time in whole seconds", "generate.rs", ".wrapping_add(draws.below(DAY_MS));\n    limited", ".wrapping_add(draws.below(DAY_MS) / 1_000 * 1_000);\n    limited"),
 ("416 a limit shares the number of the message before", "generate.rs", "listener.tell(&Event::Limit { message, at_ns, account, limit })?;", "message -= 1;\n                    listener.tell(&Event::Limit { message, at_ns, account, limit })?;"),
 ("417 a limit at the end is written", "generate.rs", "if at_ms < end {\n                waiting.push(Reverse(Waiting { at_ms, place: Place::Limit", "if at_ms <= end {\n                waiting.push(Reverse(Waiting { at_ms, place: Place::Limit"),
 ("417 not counted", "generate.rs", "counts.limits_beyond_range += 1;", ""),
 ("418 a limit before the payments", None, [("generate.rs", "    Payment { account: u32, closing_day: u32, second: bool },\n    Limit { account: u32 },\n", "    Limit { account: u32 },\n    Payment { account: u32, closing_day: u32, second: bool },\n")], None),
 ("419 and 421 a draw at a share of 0 hits", "generate.rs", "draws.chance(settings.request_limit_permille)", "draws.chance(settings.request_limit_permille.max(1))"),
 ("378 purchases never cleared not drawn at 5", "generate.rs", "params.rules.holds().is_some_and(|holds| Draws", "params.rules.holds().filter(|_| params.rules.limits().is_none()).is_some_and(|holds| Draws"),
 ("251 nobody pays at 5", "generate.rs", "let mut cardholders = params.rules.payments().map(", "let mut cardholders = params.rules.payments().filter(|_| params.rules.limits().is_none()).map("),
 ("349 the oracle has no late fee at 5", "model.rs", "params.rules.late_fees().map_or(", "params.rules.late_fees().filter(|_| params.rules.limits().is_none()).map_or("),
 ("387 the oracle's term a day longer at 5", "model.rs", "|holds| holds.hold_days", "|holds| holds.hold_days + u32::from(params.rules.limits().is_some())"),
 # checker
 ("432 a payload byte is not looked at", "check.rs", "is_normal && r.payload == [0; 64],", "is_normal && r.payload[..63] == [0; 63],"),
 ("433 a second limit may share the message", "check.rs", "            self.expect(holds, 9, i);\n            return;", "            self.expect(holds || class == RecordClass::Data(RecordKind::LimitSet), 9, i);\n            return;"),
 ("434 limits before payments", "check.rs", "RecordClass::Data(RecordKind::LimitSet) => (6, r.domain_id, 0),", "RecordClass::Data(RecordKind::LimitSet) => (4, r.domain_id, 0),"),
 ("434 limits in no order of their own", "check.rs", "RecordClass::Data(RecordKind::LimitSet) => (6, r.domain_id, 0),", "RecordClass::Data(RecordKind::LimitSet) => (6, 0, 0),"),
 ("435 limits counted as other", "check.rs", "RecordClass::Data(RecordKind::LimitSet) => &mut c.limit_set,", "RecordClass::Data(RecordKind::LimitSet) => &mut c.other,"),
 ("437 a limit to any slot", "check.rs", "matches!(kind, RecordKind::AccountOpen | RecordKind::LimitSet) {\n            return self.plan.account_of_auth(r.domain_id).is_some();", "matches!(kind, RecordKind::AccountOpen | RecordKind::LimitSet) {\n            return kind == RecordKind::LimitSet || self.plan.account_of_auth(r.domain_id).is_some();"),
 ("438 a second limit is allowed", "check.rs", "self.limited.insert(account)\n            && self", "(self.limited.insert(account) || true)\n            && self"),
 ("438 only a limit in the range counts as the first", "check.rs", "self.limited.insert(account)\n            && self.cycle_days.contains_key(&account)\n            && (i64::from(settings.request_limit_min)..=i64::from(settings.request_limit_max)).contains(&r.primary_value);", "self.cycle_days.contains_key(&account)\n            && (i64::from(settings.request_limit_min)..=i64::from(settings.request_limit_max)).contains(&r.primary_value)\n            && self.limited.insert(account);"),
 ("438 the opening is not asked for", "check.rs", "            && self.cycle_days.contains_key(&account)\n", ""),
 ("438 the highest amount is outside", "check.rs", "..=i64::from(settings.request_limit_max)).contains", "..i64::from(settings.request_limit_max)).contains"),
 ("438 one below the lowest is inside", "check.rs", "(i64::from(settings.request_limit_min)..=", "(i64::from(settings.request_limit_min) - 1..="),
 ("438 the amount in 32 bits", "check.rs", ".contains(&r.primary_value);\n        self.expect(holds, 20, i);", ".contains(&i64::from(r.primary_value as u32));\n        self.expect(holds, 20, i);"),
 ("388 W19 not judged at 5", "check.rs", "self.expect(end.is_none_or(|b| self.counts.tick <= b), 19, i);", "self.expect(self.params.rules.limits().is_some() || end.is_none_or(|b| self.counts.tick <= b), 19, i);"),
 ("283 W17 not judged at 5", "check.rs", "self.expect(u64::from(payload.payment_number()) == expected, 17, i);", "self.expect(self.params.rules.limits().is_some() || u64::from(payload.payment_number()) == expected, 17, i);"),
 ("284 W18 not judged at 5", "check.rs", "self.expect(holds, 18, i);", "self.expect(holds || self.params.rules.limits().is_some(), 18, i);"),
 ("282 W16 without the payments at 5", "check.rs", "|| world.payments == self.counts.payment)", "|| self.params.rules.limits().is_some() || world.payments == self.counts.payment)"),
 # mutations
 ("443 version 4 has the kinds", "request.rs", "4 => &MUTATION_KINDS[..46],", "4 => &MUTATION_KINDS,"),
 ("132 mutate refuses a base of version 5", "mutate.rs", "matches!(base.params.rules, Rules::Unknown(_))", "matches!(base.params.rules, Rules::Unknown(_) | Rules::V5(..))"),
 ("445 limits are no message for kind 1", "mutate/targets.rs", "K::DuplicateLeg | K::UnknownKind | K::WrongSlotKind | K::SlotOutOfPlan => messages(&|_| true),", "K::DuplicateLeg | K::UnknownKind | K::WrongSlotKind | K::SlotOutOfPlan => messages(&|m| !m.is(LimitSet)),"),
 ("445 limits are no data record for kinds 8 and 11 and 23 to 28", "mutate/targets.rs", "self.messages.iter().flat_map(|m| legs(m.first)).collect()", "self.messages.iter().filter(|m| !m.is(LimitSet)).flat_map(|m| legs(m.first)).collect()"),
 ("446 another draw at version 5", "mutate.rs", "let mut draws = Draws::new(request.seed, Concern::Mutation, &key);", "let mut draws = Draws::new(request.seed ^ u64::from(params.rules.limits().is_some()), Concern::Mutation, &key);"),
 ("447 mutate loses the limits beyond the range", "mutate.rs", "        records: stream.counts.clone(),", "        world: super::WorldCounts { limits_beyond_range: 0, ..base.world.clone() },\n        records: stream.counts.clone(),"),
 ("447 edited loses the limits beyond the range", "edited.rs", "        records,\n", "        records,\n        world: super::WorldCounts { limits_beyond_range: 0, ..base.world.clone() },\n"),
 ("448 the copy behind the CHECKPOINT", "mutate/edit.rs", "K::LimitRepeated => self.insert_before(index.next_tick(at) + 1,", "K::LimitRepeated => self.insert_before(index.next_tick(at) + 2,"),
 ("449 the drawn value may be the same", "mutate/edit.rs", "if v + 1 < limit.primary_value { v + 1 } else { v + 2 }", "if v < limit.primary_value { v + 1 } else { v + 2 }"),
 ("449 the CRC of the copy is the old one", "mutate/edit.rs", "                reseal(&mut limit);\n", ""),
 ("450 65,535 is offered", "mutate/edit.rs", "[0, -1, 65_536, i64::MAX, i64::MIN]", "[0, -1, 65_535, i64::MAX, i64::MIN]"),
 ("452 63 bytes only", "mutate/edit.rs", "let byte = draws.below(64) as usize;", "let byte = draws.below(63) as usize;"),
 ("453 the limit behind the opening", "mutate/edit.rs", "K::LimitBeforeOpening => self.move_before(target.partner.unwrap_or(at), at),", "K::LimitBeforeOpening => self.move_before(target.partner.unwrap_or(at) + 1, at),"),
 ("454 one leg only", "mutate/edit.rs", "self.message(target.partner.unwrap_or(at)));\n            }", "self.message(target.partner.unwrap_or(at))[..1].to_vec());\n            }"),
 ("454 the first request, not the last", "mutate/targets.rs", "                        last.insert(m.account, m.first);", "                        last.entry(m.account).or_insert(m.first);"),
 ("455 kind 53 does not touch the request", None, [("mutate/targets.rs", "[Some(self.unit), self.partner].into_iter().flatten()", "[Some(self.unit), self.partner.filter(|p| *p > self.unit)].into_iter().flatten()")], None),
 # more
 ("131 a finished target with other limits is taken", "mutate.rs", "&& found.params == base.params", "&& { let (mut a, mut b) = (found.params.clone(), base.params.clone()); let _ = (a.set_rules_version(4), b.set_rules_version(4)); a == b }"),
 ("085 a stream with other limits is taken for the one asked for", "generate.rs", "&& found.params == *params", "&& { let (mut a, mut b) = (found.params.clone(), params.clone()); let _ = (a.set_rules_version(4), b.set_rules_version(4)); a == b && found.rules_version() == params.rules.version() }"),
 ("164 unknown_kind offers 6 at 5", "mutate/edit.rs", "highest.code() + 1", "(highest.code() + 1).min(6)"),
 ("416 a limit addressed to the ledger", "generate.rs", "limit_set(*message, *at_ns, ids.auth(*account), *limit)", "limit_set(*message, *at_ns, ids.ledger(*account), *limit)"),
 ("432 only the payload of a limit is looked at", "check.rs", "is_normal && r.payload == [0; 64],", "r.payload == [0; 64],"),
 ("434 END_OF_STREAM before the limits", "check.rs", "RecordClass::EndOfStream => (7, 0, 0),", "RecordClass::EndOfStream => (5, u32::MAX, u16::MAX),"),
 ("424 the generator counts limits as other", "manifest.rs", "RecordClass::Data(RecordKind::LimitSet) => &mut self.limit_set,", "RecordClass::Data(RecordKind::LimitSet) => &mut self.tick,"),
]
ENV.update(CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_DEV_OPT_LEVEL="1")
NAMES = ["nc_gym_card", "world_check", "world_params", "world_gen", "world_mutate"]
def sh(cmd, **k): return subprocess.run(cmd, cwd=SRC, env=ENV, text=True, capture_output=True, **k)
ALL = [("none", None, [], None)] + P
def build(only):
    for i, (name, f, a, b) in enumerate(ALL):
        if only and str(i) not in only: continue
        edits = [(f, a, b)] if f else a
        kept = {}
        try:
            for g, x, y in edits:
                s = open(W + g).read(); kept.setdefault(g, s)
                assert s.count(x) == 1, (name, g, s.count(x))
                open(W + g, "w").write(s.replace(x, y))
            r = sh(["cargo", "test", "-p", "nc-gym-card", *TESTS, "--no-run"])
        finally:
            for g, s in kept.items(): open(W + g, "w").write(s)
        d = f"{S}/plants/bin/{i}"; subprocess.run(["rm", "-rf", d]); os.makedirs(d)
        if r.returncode:
            open(d + "/broken", "w").write(r.stderr); print(i, name, "DOES NOT COMPILE", re.findall(r"^error.*$", r.stderr, re.M)[:2], flush=True); continue
        for exe in re.findall(r"Executable .*?\((\S+)\)", r.stderr):
            shutil.copy(exe if exe.startswith("/") else SRC + "/" + exe, d)
        shutil.copy(S + "/plants/target/debug/card-year", d + "/card-year")
        print(i, name, "built", flush=True)
def run(which):
    for i in which:
        d = f"{S}/plants/bin/{i}"; name = ALL[i][0]
        if not os.path.exists(d + "/card-year"): continue
        tmp = S + "/plants/target/debug/card-year.new"; shutil.copy(d + "/card-year", tmp); os.replace(tmp, S + "/plants/target/debug/card-year")
        failed, passed, log = [], 0, ""
        for n in NAMES:
            exe = [d + "/" + e for e in os.listdir(d) if e.startswith(n + "-")][0]
            try: r = subprocess.run([exe] + (["world::"] if n == "nc_gym_card" else []), cwd=SRC + "/gym/card-year", env=ENV, text=True, capture_output=True, timeout=300); t = r.stdout + r.stderr
            except subprocess.TimeoutExpired: t = "test TIMEOUT ... FAILED\n"
            log += t; failed += [n + ": " + x for x in re.findall(r"^test (\S+).*FAILED$", t, re.M)]; passed += sum(int(x) for x in re.findall(r"(\d+) passed", t))
        failed = [x for x in failed if not x.endswith("held_for_this_generator_version") or "limits" not in x]
        open(d + "/log", "w").write(log)
        line = f"{i} {name}: {'CAUGHT' if failed else 'MISSED'} ({len(failed)} failed, {passed} passed): " + ", ".join(sorted(failed)[:8])
        print(line, flush=True); print(line, file=open(S + "/plants/outcomes.txt", "a"))
if sys.argv[1] == "build": build(sys.argv[2:])
elif sys.argv[1] == "run": run([int(x) for x in sys.argv[2:]])
else: print(len(ALL))
