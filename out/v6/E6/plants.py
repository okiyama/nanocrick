#!/usr/bin/env python3
"""plants.py REPO COMMIT OUT: one defect at a time in a clone REPO of the lane's worktree at COMMIT; build the named test
programs with it and keep them under OUT/<plant>/. Then run `bash OUT/run.sh` in a slot, and `plants.py --report OUT`.
A plant is red when at least one test named for its line fails."""
import json, os, re, shutil, subprocess, sys
G = 'gym/card-year/'
W, N, E, I, L = G+'src/wire/', G+'src/ops/network.rs', G+'src/ops/edge.rs', G+'src/ops/issuer.rs', G+'src/ops/limit.rs'
S, A, H, C = G+'src/settle/settlement.rs', G+'src/run/assemble/addressed.rs', G+'src/run/change.rs', G+'src/ops/chain.rs'
# name: (file, old, new, test programs, lines, tests that must go red)
P = {
 'CHAIN-3': (C, 'if constants.rules_version() >= 5 {', 'if constants.rules_version() == 5 {', 'ops', 'OPS-079', 'the_chain_of_version_6_declares'),
 'TIMER-EXCLUSIVE': (N, 'leg.answer_ms() > standin.timer_ms', 'leg.answer_ms() >= standin.timer_ms', 'ops stand-in', 'OPS-080', 'the_network_answers_by|s01_'),
 'LATE-IS-IN-TIME': (N, '(true, true, false) => NETWORK_DECLINES', '(true, true, false) => ROUTE_AGREES', 'ops stand-in', 'OPS-081', 'the_network_answers_by|s07_'),
 'NO-ROUTE-IS-LATE': (N, '(false, ..) => ROUTE_DIFFERS', '(false, true, _) => NETWORK_DECLINES,\n            (false, false, _) => ROUTE_DIFFERS', 'ops stand-in', 'OPS-081', 'the_network_answers_by|s05_'),
 'MAX-EXCLUSIVE': (N, 'amount > i64::from(standin.max_amount)', 'amount >= i64::from(standin.max_amount)', 'ops stand-in', 'OPS-081', 'the_network_answers_by|s07_'),
 'SUM-EXCLUSIVE': (N, 'sum > i64::from(standin.day_sum)', 'sum >= i64::from(standin.day_sum)', 'ops stand-in', 'OPS-081', 'the_network_answers_by|s08_'),
 'COUNT-EXCLUSIVE': (N, 'count > u32::from(standin.day_count)', 'count >= u32::from(standin.day_count)', 'ops stand-in', 'OPS-081', 'the_network_answers_by|s10_'),
 'REPEAT-APPROVED': (N, 'agrees && late && n >= next', 'agrees && late', 'ops stand-in', 'OPS-082', 'the_network_answers_by|s19_|s20_'),
 'NEXT-ONLY-WHEN-LATE': (N, '            if n >= next {', '            if n >= next && late {', 'ops stand-in', 'OPS-082', 'the_network_answers_by|s20_'),
 'DECLINE-COUNTS': (N, '        return false;\n    }\n    // Both', '        auth.set_standin_count(count as u8);\n        return false;\n    }\n    // Both', 'ops stand-in', 'OPS-082', 'the_network_answers_by|s09_'),
 'WRITES-FOR-AN-ADVICE': (N, '        } else if RecordKind::from_code(rec.category_code', '        } else if rec.category_code == 7 && self.constants.standin().is_some() {\n            AuthSlot(slot).set_network_next(1);\n        } else if RecordKind::from_code(rec.category_code', 'ops', 'OPS-083', 'card_network_treats_every_record_but'),
 'DOMAIN-NOT-COMPARED': (N, 'self.constants.account_of_auth(rec.domain_id).and_then', 'self.constants.account_of_auth(leg.account_slot()).and_then', 'ops', 'OPS-084', 'not_addressed_to_an_auth_slot'),
 'NETWORK-READS-STATUS': (N, 'if agrees && late && n >= next {', 'if agrees && late && n >= next && auth.status() != 0 {', 'ops stand-in', 'OPS-085', 'the_network_reads_its_own|s25_'),
 'COUNT-IN-8-BITS': (N, 'let count = u32::from(auth.standin_count()).wrapping_add(1);', 'let count = u32::from(auth.standin_count() + 1);', 'ops', 'OPS-086', 'the_network_reads_its_own|no_operator_panics'),
 'SUM-IN-32-BITS': (N, 'i64::from(auth.standin_sum()).wrapping_add(amount)', 'i64::from(auth.standin_sum().wrapping_add(amount as u32))', 'ops', 'OPS-086', 'the_network_reads_its_own'),
 'NEXT-PANICS': (N, 'auth.set_network_next(n.wrapping_add(1));', 'auth.set_network_next(n + 1);', 'ops', 'OPS-087', 'request_number_65535|no_operator_panics'),
 'PAYMENT-AS-VERSION-2': (N, 'take_in(rec, slot, self.constants.rules_version());', 'take_in(rec, slot, if self.constants.rules_version() == 6 { 2 } else { self.constants.rules_version() });', 'ops stand-in', 'OPS-088', 'card_network_treats_every_record_but|s63_'),
 'STANDIN-HOLDS': (I, '            // Sent, and no', '            auth.set_holds_window(auth.holds_window().wrapping_add(rec.primary_value as u32));\n            // Sent, and no', 'ops stand-in', 'OPS-089', 'the_issuer_logs|s02_'),
 'ISSUER-DECIDES-ANYHOW': (I, 'NETWORK_DECLINES if rules_version >= 6', 'NETWORK_DECLINES if rules_version >= 7', 'ops stand-in', 'OPS-090', 'the_issuer_logs|s07_'),
 'STANDIN-NOT-SENT': (I, 'provisional hold: the issuer does not know of it before the advice.\n            return EMIT;', 'provisional hold: the issuer does not know of it before the advice.\n            return DROP;', 'ops stand-in', 'OPS-091', 'the_issuer_logs|s02_'),
 'ADVICE-REPLACES-LEGS': (I, 'approval.set_legs(approval.legs() | legs::ADVICE);', 'approval.set_legs(legs::ADVICE);', 'ops stand-in', 'OPS-092', 'an_advice_sets_one_bit|s02_'),
 'ADVICE-SENT': (I, '| legs::ADVICE);\n        DROP', '| legs::ADVICE);\n        EMIT', 'ops stand-in', 'OPS-093', 'an_advice_sets_one_bit|s02_'),
 'ISSUER-READS-THE-ANSWER': (I, 'NETWORK_APPROVES if rules_version >= 6 =>', 'NETWORK_APPROVES if rules_version >= 6 && LegPayload(&rec.payload).answer_ms() > 0 =>', 'ops', 'OPS-094', 'the_issuer_logs'),
 'LIMIT-SKIPS-LATE': (L, '(Some(RecordKind::AuthDecide), Some(account)) =>', '(Some(RecordKind::AuthDecide), Some(_)) if rec.op_scratch[1] >= 3 => rec.op_scratch[LIMIT_SCRATCH] = WITHIN_LIMIT,\n            (Some(RecordKind::AuthDecide), Some(account)) =>', 'ops stand-in', 'OPS-095', 'card_limit_treats_every|s53_|s54_'),
 'EDGE-REFUSES-A-LIMIT': (E, 'if kind == RecordKind::LimitSet {', 'if kind == RecordKind::LimitSet && c.rules_version() == 6 {\n            return false;\n        }\n        if kind == RecordKind::LimitSet {', 'ops stand-in', 'OPS-096', 'card_edge_judges_every|s53_'),
 'ADVICE-AT-VERSION-5': (W+'record.rs', '7 if rules_version == 6 =>', '7 if rules_version >= 5 =>', 'ops stand-in wire', 'OPS-097 SETTLE-089', 'below_version_6_category_code_7|s43_|version_6_knows_seven'),
 'ANSWER-IS-RESERVED': (W+'layout.rs', 'let answers = rules_version == 6', 'let answers = rules_version == 66', 'ops stand-in wire', 'STANDIN-011 STANDIN-013', 'an_authorization_leg_may_carry|s02_|the_reserved_bytes_of_a_leg'),
 'ANSWER-ON-ANY-LEG': (W+'layout.rs', 'rules_version == 6 && matches!(kind, crate::wire::RecordKind::AuthDecide | crate::wire::RecordKind::AuthRecord)', 'rules_version == 6', 'ops stand-in wire', 'STANDIN-017', 'an_authorization_leg_may_carry|s72_|the_reserved_bytes_of_a_leg'),
 'COUNT-HELD-BACK': (N, '            let next = auth.network_next();\n', '            if let Some((d, c)) = self.held.take() {\n                if d == rec.domain_id {\n                    auth.set_standin_count(c);\n                }\n            }\n            let next = auth.network_next();\n', 'stand-in', 'OPS-098', 'a_stop_|s41_|s64_'),
 'COUNTERS-OF-THE-PROCESS': (N, '            let next = auth.network_next();\n', '            if self.fresh.replace(false) {\n                auth.set_standin_sum(0);\n                auth.set_standin_count(0);\n            }\n            let next = auth.network_next();\n', 'stand-in', 'OPS-099', 'a_stop_|s41_|s64_'),
 'RESET-SKIPS-CLOSED-ACCOUNTS': (S, '            auth.set_standin_sum(0);\n', '            if auth.status() == 0 {\n                continue;\n            }\n            auth.set_standin_sum(0);\n', 'settle stand-in', 'TICK-040', 'ends_the_counters_of_every_account|s25_'),
 'RESET-OF-THE-FIRST-ACCOUNTS': (S, 'fn end_standin_day(&self) {\n        for account in 0..self.k.accounts() {', 'fn end_standin_day(&self) {\n        for account in 0..self.k.accounts().min(2) {', 'settle stand-in', 'TICK-040', 'ends_the_counters_of_every_account|s68_'),
 'RESET-AT-EVERY-STEP': (S, 'if !closed.is_empty() && self.k.standin()', 'if self.k.standin()', 'settle stand-in', 'TICK-041', 'ends_the_counters_of_every_account|s11_'),
 'RESET-OF-THE-NEXT-NUMBER': (S, '            auth.set_standin_count(0);\n', '            auth.set_standin_count(0);\n            auth.set_network_next(0);\n', 'settle stand-in', 'TICK-042', 'ends_the_counters_of_every_account|s11_'),
 'RESET-OF-THE-LIMIT-COUNT': (S, '            auth.set_standin_count(0);\n', '            auth.set_standin_count(0);\n            auth.set_cycle_requests(0);\n', 'settle stand-in', 'TICK-043 TICK-045', 's67_|a_cycle_close_sets|one_midnight_step|over_the_leap'),
 'RESET-LOOKS-AT-THE-SUM': (S, '            auth.set_standin_sum(0);\n', '            if auth.standin_sum() == 0 {\n                continue;\n            }\n            auth.set_standin_sum(0);\n', 'settle', 'TICK-044', 'ends_the_counters_of_every_account'),
 'STANDIN-NEVER-OPENS': (S, 'response::STANDIN_APPROVED => rules_version >= 6,', 'response::STANDIN_APPROVED => rules_version >= 7,', 'settle stand-in', 'TICK-039', 'opens_with_its_record_and_its_advice|s02_'),
 'RECON-COUNTS-STANDIN': (S, 'if log_entry(log, n - base) == response::APPROVED {', 'if matches!(log_entry(log, n - base), response::APPROVED | response::STANDIN_APPROVED) {', 'settle stand-in', 'TICK-039', 'counts_no_break|s02_'),
 'FEES-STOP-AT-5': (W+'plan.rs', 'if p.rules_version >= 3 { [p.late_fee_first', 'if p.rules_version >= 3 && p.rules_version < 9 { [p.late_fee_first', 'wire', '-', ''),
 'NO-FEE-AT-6': (S, 'if let Some(amounts) = self.k.late_fees() {', 'if let Some(amounts) = self.k.late_fees().filter(|_| self.k.rules_version() != 6) {', 'settle stand-in', 'TICK-045', 'fee|s62_'),
 'ADVICE-NOT-NOTED': (A, 'advised: constants.standin().is_some()', 'advised: false', 'settle stand-in', 'SETTLE-089 SETTLE-090', 'is_visited_in_the_window_of_its_advice|an_advice_is_noted|s36_|over_wild_streams'),
 'ADVICE-NOTED-AT-5': (A, 'advised: constants.standin().is_some()', 'advised: true', 'settle', 'SETTLE-089', 'an_advice_is_noted'),
 'OPENS-WITHOUT-ADVICE': (S, '=> approval.legs() & legs::ADVICE != 0,', '=> true,', 'settle stand-in', 'SETTLE-091', 'opens_with_its_record_and_its_advice|s03_|is_visited_in_the_window'),
 'WAITING-IS-DUE': (S, 'fn is_due(approval: &ApprovalSlot<SlotRef<\'_>>, rules_version: u32) -> bool {\n', 'fn is_due(approval: &ApprovalSlot<SlotRef<\'_>>, rules_version: u32) -> bool {\n    if approval.response() == response::STANDIN_APPROVED && approval.state() == state::PENDING && approval.legs() & 1 != 0 {\n        return true;\n    }\n', 'settle stand-in', 'SETTLE-091', 'is_visited_in_the_window|s27_|s40_'),
 'PAYMENT-HELD-BACK': (N, '            take_in(rec, slot, self.constants.rules_version());', '            if let Some(p) = self.before.replace(Some(*rec)) {\n                if p.domain_id == rec.domain_id {\n                    take_in(&p, slot, self.constants.rules_version());\n                }\n            }', 'stand-in', 'OPS-048', 'a_stop_|s41_|s64_'),
 'REQUEST-NOT-COUNTED': (L, '        auth.set_cycle_requests(auth.cycle_requests().wrapping_add(1));\n', '', 'stand-in', 'OPS-074', 'a_stop_|s41_|s64_'),
 'RESUMED-AS-ADVISED': (S, '            let settled = step.settle(last, self.visits.take());\n', '            if !core::mem::replace(&mut self.begun, true) && last != 0 {\n                for (a, n) in (0..step.k.accounts()).flat_map(|a| (0..step.k.params().approvals).map(move |n| (a, n))) {\n                    let mut p = step.approval(a, n);\n                    if p.response() == 6 && p.state() == state::PENDING {\n                        p.set_legs(p.legs() | legs::ADVICE);\n                    }\n                }\n            }\n            let settled = step.settle(last, self.visits.take());\n', 'stand-in', 'SETTLE-092', 'a_stop_|s41_|s64_|a_process_that_resumes'),
 'TIMER-RANGE': (W+'consts.rs', '0..=4_294_967_294;', '0..=4_294_967_295;', 'wire stand-in', 'RUN-229 STANDIN-001', 'version_6_accepts_each|s44_'),
 'COUNT-RANGE': (W+'consts.rs', 'STANDIN_DAY_COUNT_RANGE: core::ops::RangeInclusive<u32> = 0..=255;', 'STANDIN_DAY_COUNT_RANGE: core::ops::RangeInclusive<u32> = 0..=256;', 'wire stand-in', 'RUN-229 STANDIN-004', 'version_6_accepts_each|s44_'),
 'SUM-BEFORE-MAX': (W+'plan.rs', '("STANDIN_MAX_AMOUNT", standin[1], STANDIN_AMOUNT_RANGE),\n            ("STANDIN_DAY_SUM", standin[2], STANDIN_AMOUNT_RANGE),', '("STANDIN_DAY_SUM", standin[2], STANDIN_AMOUNT_RANGE),\n            ("STANDIN_MAX_AMOUNT", standin[1], STANDIN_AMOUNT_RANGE),', 'wire', 'RUN-229', 'are_refused_in_their_order'),
 'JUDGED-AT-5': (W+'plan.rs', 'let standin = if p.rules_version >= 6 {', 'let standin = if p.rules_version >= 5 {', 'wire stand-in', 'RUN-230', 'below_version_6_any_values|s44_'),
 'STANDIN-AT-5': (W+'plan.rs', 'let p = &self.params;\n        if p.rules_version >= 6 {', 'let p = &self.params;\n        if p.rules_version >= 5 {', 'wire', 'RUN-231', 'below_version_6_any_values'),
 'VERSION-4-APPLIED-TO-6': (H, 'manifest_version == AFTER && options', 'manifest_version >= AFTER && options', 'lib', 'RUN-233', 'a_stream_of_version_6_is_run'),
 'VERSION-6-APPLIED-TO-ANY': (H, 'Some(asked) if asked != manifest_version &&', 'Some(asked) if asked != 6 && asked != manifest_version &&', 'lib change', 'RUN-234', 'a_stream_of_version_6_is_run|a_version_that_the_manifest'),
 'LEDGER-OF-VERSION-1': (W+'layout.rs', '        3..=6 => 2,', '        3..=5 => 2,', 'wire', 'STANDIN-026 (layout)', 'the_slots_other_than_auth'),
 'AUTH-OF-VERSION-1': (W+'layout.rs', '        6 => 2,\n        _ => 0,', '        _ => 0,', 'wire', 'STANDIN-026 (layout)', 'an_auth_slot_of_version_6'),
}
# State that a process holds and an image does not.
def field(name, ty, init): return [(N, '    constants: RunConstants,\n}', f'    constants: RunConstants,\n    {name}: {ty},\n}}'), (N, 'CardNetwork { constants }', f'CardNetwork {{ constants, {name}: {init} }}')]
MORE = {
 'PAYMENT-HELD-BACK': field('before', 'core::cell::Cell<Option<WireRecord>>', 'core::cell::Cell::new(None)'),
 'COUNT-HELD-BACK': field('held', 'core::cell::Cell<Option<(u32, u8)>>', 'core::cell::Cell::new(None)') + [(N, '            if n >= next {\n', '            if approved {\n                self.held.set(Some((rec.domain_id, auth.standin_count())));\n                auth.set_standin_count(auth.standin_count() - 1);\n            }\n            if n >= next {\n')],
 'COUNTERS-OF-THE-PROCESS': field('fresh', 'core::cell::Cell<bool>', 'core::cell::Cell::new(true)'),
 'RESUMED-AS-ADVISED': [(S, '    visited: u64,\n}\n\nimpl Settlement {', '    visited: u64,\n    begun: bool,\n}\n\nimpl Settlement {'), (S, 'visits: Visits::everything(), visited: 0 }', 'visits: Visits::everything(), visited: 0, begun: false }'), (S, 'constants, visits, visited: 0 }', 'constants, visits, visited: 0, begun: false }')],
}
del P['FEES-STOP-AT-5']

def edit(repo, f, a, b):
    p = os.path.join(repo, f); s = open(p).read()
    if s.count(a) < 1: raise SystemExit(f'{f}: nothing to change: {a[:80]!r}')
    open(p, 'w').write(s.replace(a, b, 1))

def build(repo, commit, out, only):
    sh = lambda *c: subprocess.run(c, cwd=repo, check=True)
    sh('git', 'checkout', '-q', '-f', commit); os.makedirs(out, exist_ok=True)
    run = open(os.path.join(out, 'run.sh'), 'w'); run.write(f'cd {repo}/gym/card-year\n')
    for name, (f, a, b, programs, lines, tests) in P.items():
        if only and name not in only: continue
        edit(repo, f, a, b)
        for m in MORE.get(name, []): edit(repo, *m)
        d = os.path.join(out, name); shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
        args = [x for p in programs.split() for x in (['--lib'] if p == 'lib' else ['--test', p])]
        r = subprocess.run(['cargo', 'test', '--no-run', '--message-format=json', '-p', 'nc-gym-card', *args], cwd=repo, capture_output=True, text=True)
        for l in r.stdout.splitlines():
            m = json.loads(l)
            if m.get('reason') == 'compiler-message' and m['message']['level'] == 'error': print(name, m['message']['rendered'][:900])
            if m.get('executable') and m['profile']['test']: shutil.copy(m['executable'], d)
        n = len(os.listdir(d)); print(name, 'built' if n == len(programs.split()) else f'NOT BUILT ({n})', flush=True)
        names = ' '.join(t for t in re.split(r'\|', tests) if t)
        run.write(f'for b in {d}/*-*; do echo "== {name} $(basename $b)"; timeout 120 $b {names}; done\n')
        sh('git', 'checkout', '-q', '-f', '.')

def report(out):
    log = open(os.path.join(out, 'run.log')).read(); red = {}
    for part in re.split(r'(?m)^== ', log)[1:]:
        head, body = part.split('\n', 1); name = head.split()[0]
        if name not in P: continue
        fails = re.findall(r'^test (\S+) \.\.\. FAILED', body, re.M)
        msg = {m[0]: m[1].strip().split('\n')[0] for m in re.findall(r"thread '([^']+)'[^\n]*panicked at [^\n]*\n((?:.*\n)+?)(?=note:|\n|stack)", body)}
        red.setdefault(name, []).extend((t, msg.get(t, '')) for t in fails)
    for name in P:
        if name not in red: print('NOT RUN ', name); continue
        r = red[name]; print('RED     ' if r else 'SILENT  ', name, '|', P[name][4], '|', '; '.join(f'{t}: {m[:150]}' for t, m in r[:3]), f'(+{len(r)-3})' if len(r) > 3 else '')

if sys.argv[1] == '--report': report(sys.argv[2])
else: build(*[os.path.expanduser(x) for x in sys.argv[1:4]], sys.argv[4:])
