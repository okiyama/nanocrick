"""Plants one defect at a time in a copy of the source, builds the world tests and runs them under the machine lock."""
import os, re, shutil, subprocess, sys
S = os.path.dirname(os.path.abspath(__file__))
SRC = S + "/plants/repo"; W = SRC + "/gym/card-year/src/world/"
ENV = dict(os.environ, CARGO_BUILD_JOBS="4", CARGO_TARGET_DIR=S + "/plants/target", PATH=os.path.expanduser("~/.cargo/bin:") + os.environ["PATH"])
TESTS = "--lib --test world-gen --test world-check --test world-mutate --test world-params".split()
P = [
 ("370 default share 11", "params.rs", "HoldParams { hold_days: 7, uncleared_permille: 10 }", "HoldParams { hold_days: 7, uncleared_permille: 11 }"),
 ("369 one value of the set", "params.rs", "clearing_lag_weights: vec![40, 30, 30]", "clearing_lag_weights: vec![40, 31, 30]"),
 ("371 set 4 again resets the holds", "params.rs", "self.rules.holds().cloned().unwrap_or_default()", "HoldParams::default()"),
 ("372 set 3 from 4 loses the fees", "params.rs", "3 => Rules::V3(payments(), late_fees()),", "3 => Rules::V3(payments(), if self.rules.holds().is_some() { LateFeeParams::default() } else { late_fees() }),"),
 ("373 set 2 from 4 loses the payments", "params.rs", "2 => Rules::V2(payments()),", "2 => Rules::V2(if self.rules.holds().is_some() { PaymentParams::default() } else { payments() }),"),
 ("374 a hold setting at version 3 is taken in silence", "params.rs", "Rules::V4(.., holds) => holds.set(name, value),", "Rules::V4(.., holds) => holds.set(name, value),\n                Rules::V3(..) => Some(()),"),
 ("375 3,661 days", "params.rs", "self.hold_days, 1..=3_660", "self.hold_days, 1..=3_661"),
 ("375 0 days", "params.rs", "self.hold_days, 1..=3_660", "self.hold_days, 0..=3_660"),
 ("375 1,001 per 1,000", "params.rs", "self.uncleared_permille, 0..=1_000", "self.uncleared_permille, 0..=1_001"),
 ("376 a term one day short of the lags", "params.rs", "(holds.hold_days as usize) < longest_lag", "(holds.hold_days as usize) + 1 < longest_lag"),
 ("377 the term equal to the lags refused", "params.rs", "(holds.hold_days as usize) < longest_lag", "(holds.hold_days as usize) <= longest_lag"),
 ("305 payments not judged at 4", "params.rs", "if let Some(payments) = self.rules.payments() {\n            payments.validate()?;", "if let Some(payments) = self.rules.payments().filter(|_| self.rules.holds().is_none()) {\n            payments.validate()?;"),
 ("345 fees not judged at 4", "params.rs", "if let Some(fees) = self.rules.late_fees() {\n            fees.validate()?;", "if let Some(fees) = self.rules.late_fees().filter(|_| self.rules.holds().is_none()) {\n            fees.validate()?;"),
 ("381 the two lines in the other order", "params.rs", "[(days, self.hold_days), (permille, self.uncleared_permille)]", "[(permille, self.uncleared_permille), (days, self.hold_days)]"),
 ("382 and 384 no line for the approvals never cleared", None, [("manifest.rs", "let has_holds = params.rules.holds().is_some();", "let has_holds = false;"), ("manifest.rs", "if self.params.rules.holds().is_some() {", "if false {")], None),
 ("383 the line at version 3 too", None, [("manifest.rs", "let has_holds = params.rules.holds().is_some();", "let has_holds = params.rules.late_fees().is_some();"), ("manifest.rs", "if self.params.rules.holds().is_some() {", "if self.params.rules.late_fees().is_some() {")], None),
 ("385 the reader does not judge the holds", "params.rs", "if let Some(holds) = self.rules.holds() {\n            holds.validate()?;", "if let Some(holds) = self.rules.holds().filter(|h| h.hold_days != 0) {\n            holds.validate()?;"),
 ("378 the draw keyed by the day of the purchase", "generate.rs", "let key = [u64::from(attempt.account), u64::from(attempt.key_day), u64::from(attempt.candidate)];\n    params.rules", "let key = [u64::from(attempt.account), attempt.time_ms / DAY_MS, u64::from(attempt.candidate)];\n    params.rules"),
 ("379 beyond the range before never cleared", "generate.rs", "if is_never_cleared(params, &attempt) {", "if is_never_cleared(params, &attempt) && clearing_ms(params, &attempt, shop) < end {"),
 ("386 never cleared not counted", "generate.rs", "counts.approvals_never_cleared += 1;", ""),
 ("380 a draw at a share of 0 hits", "generate.rs", ".chance(holds.uncleared_permille))", ".chance(holds.uncleared_permille.max(1)))"),
 ("387 the oracle's term a day longer", "model.rs", "|holds| holds.hold_days", "|holds| holds.hold_days + 1"),
 ("388 W19 never", "check.rs", "self.expect(end.is_none_or(|b| self.counts.tick <= b), 19, i);", "let _ = end;"),
 ("391 kind 46 without a target", "mutate/targets.rs", "m.is(Clearing) && self.term_tick(m).is_some()", "m.is(Clearing) && false"),
 ("388 W19 one step late", "check.rs", "self.counts.tick <= b)", "self.counts.tick <= b + 1)"),
 ("388 W19 one step early", "check.rs", "self.counts.tick <= b)", "self.counts.tick < b)"),
 ("388 the term from the midnight before", "params.rs", "confirmed.div_ceil(a_day)", "(confirmed / a_day)"),
 ("388 the term from the next midnight always", "params.rs", "confirmed.div_ceil(a_day)", "(confirmed / a_day + 1)"),
 ("389 a term beyond the range", "check.rs", ".filter(|b| *b <= self.last_boundary)", ".map(|b| b.min(self.last_boundary))"),
 ("390 behind the CHECKPOINT", "mutate/edit.rs", "self.move_before(tick + 1, at);\n                }", "self.move_before(tick + 2, at);\n                }"),
 ("391 the last TICK is one too", "mutate/targets.rs", "self.ticks.get(end).copied().filter(|tick| Some(tick) != self.ticks.last())", "self.ticks.get(end).copied()"),
 ("392 version 3 has the kind", "request.rs", "2 | 3 => &MUTATION_KINDS[..45],", "2 | 3 => &MUTATION_KINDS,"),
 ("393 another draw at version 4", "mutate.rs", "let mut draws = Draws::new(request.seed, Concern::Mutation, &key);", "let mut draws = Draws::new(request.seed ^ u64::from(params.rules.holds().is_some()), Concern::Mutation, &key);"),
 ("394 mutate loses the count", "mutate.rs", "        records: stream.counts.clone(),", "        world: super::WorldCounts { approvals_never_cleared: 0, ..base.world.clone() },\n        records: stream.counts.clone(),"),
 ("394 edited loses the count", "edited.rs", "        records,\n", "        records,\n        world: super::WorldCounts { approvals_never_cleared: 0, ..base.world.clone() },\n"),
 ("191 payments of version 4 counted as other", "params.rs", "_ => self.version().min(*RULES_VERSIONS.end()),", "Rules::V4(..) => 1,\n            _ => self.version().min(*RULES_VERSIONS.end()),"),
 ("283 W17 not judged at 4", "check.rs", "self.expect(u64::from(payload.payment_number()) == expected, 17, i);", "self.expect(self.params.rules.holds().is_some() || u64::from(payload.payment_number()) == expected, 17, i);"),
 ("284 W18 not judged at 4", "check.rs", "self.expect(holds, 18, i);", "self.expect(holds || self.params.rules.holds().is_some(), 18, i);"),
 ("282 W16 without the payments at 4", "check.rs", "|| world.payments == self.counts.payment)", "|| self.params.rules.holds().is_some() || world.payments == self.counts.payment)"),
 ("251 nobody pays at 4", "generate.rs", "let mut cardholders = params.rules.payments().map(", "let mut cardholders = params.rules.payments().filter(|_| params.rules.holds().is_none()).map("),
 ("349 the oracle has no late fee at 4", "model.rs", "params.rules.late_fees().map_or(", "params.rules.late_fees().filter(|_| params.rules.holds().is_none()).map_or("),
 ("358 and 360 no late fee lines at 4", "params.rs", "if let Some(fees) = self.rules.late_fees() {\n            fields.extend(", "if let Some(fees) = self.rules.late_fees().filter(|_| self.rules.holds().is_none()) {\n            fields.extend("),
 ("132 mutate refuses a base of version 4", "mutate.rs", "matches!(base.params.rules, Rules::Unknown(_))", "matches!(base.params.rules, Rules::Unknown(_) | Rules::V4(..))"),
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
        open(d + "/log", "w").write(log)
        line = f"{i} {name}: {'CAUGHT' if failed else 'MISSED'} ({len(failed)} failed, {passed} passed): " + ", ".join(sorted(failed)[:8])
        print(line, flush=True); print(line, file=open(S + "/plants/outcomes.txt", "a"))
if sys.argv[1] == "build": build(sys.argv[2:])
elif sys.argv[1] == "run": run([int(x) for x in sys.argv[2:]])
else: print(len(ALL))
