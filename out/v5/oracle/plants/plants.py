#!/usr/bin/env python3
"""Wrong versions of the oracle's version 5 code; each must turn a test red.

  plants.py build WORKTREE WORKDIR   copies the crate per plant into WORKDIR and builds its tests
  plants.py run   WORKTREE WORKDIR   runs them (call it under the machine lock), writes WORKDIR/plants.log

The worktree itself is never changed. Plant '00 control' is the crate as it is. 01 to 38 are the
misreadings of gym/card-year/third-model/mid-year-rule/limit_check.py, in its order."""
import os, re, shutil, subprocess, sys

L, S, P, R, M = 'src/legs.rs', 'src/settle.rs', 'src/plan.rs', 'src/record.rs', 'src/lib.rs'
CALL = 'let within = !plan.request_limits || count_request(&mut slot, request);'
BASE = 'u64::from(u16::from_le_bytes(slot.read(2)))'
def only(cond): return [(L, CALL, 'let within = !plan.request_limits || !(' + cond + ') || count_request(&mut slot, request);')]
LOG = 'u64::from_le_bytes(slot.read(16))'
FUNDS = 'i128::from(leg.amount) > i128::from(i64::from_le_bytes(slot.read(8))) - i128::from(u32::from_le_bytes(slot.read(28)))'
OVERTAKEN = '    if request < u64::from(limit_next) {\n        return false;\n    }\n'
NEXT = 'slot.write(LIMIT_NEXT, ((request + 1) as u16).to_le_bytes());'
USED = '    if cycle_requests >= request_limit {\n        return false;\n    }\n'
COUNT = 'slot.write(CYCLE_REQUESTS, (cycle_requests + 1).to_le_bytes());'
RESET = 't.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0);'
SET = 'if slot.read(REQUEST_LIMIT) == [0; 2] {'
PUT = 'slot.write(REQUEST_LIMIT, requests.to_le_bytes());'
ROUTE = '    if !routed {\n        DECLINED_NO_ROUTE\n    }'
OPEN = '    } else if slot.0[0] != 1 {\n        DECLINED_NOT_OPEN\n'
LIMIT = '    } else if !within {\n        DECLINED_LIMIT\n'
MONEY = '    } else if i128::from(amount) > open_to_buy - holds_window {\n        DECLINED_FUNDS\n'
CODE = 'let code = response_code(slot, amount, routed, within);\n'
WRITE_LOG = 'slot.write(16, (log | code << (4 * entry)).to_le_bytes());'
WRITE_NEXT = 'slot.write(4, window_next.to_le_bytes());'
U16 = 'let requests = u16::try_from(amount).ok()?;'
ACC = 'plan.account_of_auth(slot).filter(|_| plan.request_limits)?;'
COMMON = '(1..=MAX_AMOUNT).contains(&amount)\n'
ZERO = 'return all_zero(fields.payload()).then_some(Leg {'
KIND = 'kind: Kind::LimitSet { requests },'
END = '        if self.ended {'
APPLY = 'let mut slot = Slot(&mut table[start..start + 64]);'
DERIVE = '        derive_open_to_buy(&mut t, &plan, a);'
VER = '!(1..=5).contains(&params.rules_version)'
PLANTS = [
 ('00 control', []),
 ('01 a request below window_base is not tested', only(f'request >= {BASE}')),
 ('02 a request beyond the log is not tested', only(f'request < {BASE} + 16')),
 ('03 a request with a taken log entry is not tested', only(f'request < {BASE} || request >= {BASE} + 16 || {LOG} >> (4 * (request - {BASE})) & 0xF == 0')),
 ('04 a request of an account that is not open is not tested', only('slot.0[0] == 1')),
 ('05 a request with the wrong issuer is not tested', only('routed')),
 ('06 a request declined for its amount is not counted', only(f'!({FUNDS})')),
 ('07 limit_next stays when the limit is used up', [(L, NEXT, f'if cycle_requests < request_limit {{ {NEXT} }}')]),
 ('08 limit_next is the number itself', [(L, NEXT, NEXT.replace('(request + 1)', 'request'))]),
 ('09 an overtaken request is counted and not refused', [(L, OVERTAKEN, ''), (L, NEXT, 'slot.write(LIMIT_NEXT, limit_next.max((request + 1) as u16).to_le_bytes());')]),
 ('10 an overtaken request is within the limit and not counted', [(L, OVERTAKEN, OVERTAKEN.replace('false', 'true'))]),
 ('11 an overtaken request uses one up', [(L, OVERTAKEN, OVERTAKEN.replace('return', 'slot.write(CYCLE_REQUESTS, (cycle_requests + 1).min(request_limit).to_le_bytes()); return'))]),
 ('12 numbers left out are counted', [(L, COUNT, 'slot.write(CYCLE_REQUESTS, ((u64::from(cycle_requests) + request + 1 - u64::from(limit_next)).min(u64::from(request_limit)) as u16).to_le_bytes());')]),
 ('13 one request more than the limit is approved', [(L, 'cycle_requests >= request_limit', 'cycle_requests > request_limit')]),
 ('14 the close also clears limit_next', [(S, RESET, RESET + ' t.set_u16(plan.auth(a), 44, 0);')]),
 ('15 the close also clears the limit', [(S, RESET, RESET + ' t.set_u16(plan.auth(a), 40, 0);')]),
 ('16 the count is never reset', [(S, RESET, '')]),
 ('17 the count starts again on the first of the month', [(S, RESET, ''), (S, DERIVE, DERIVE + '\n        if plan.request_limits && closed_days.iter().any(|d| civil(d.day + 1).day_of_month == 1) { t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0); }')]),
 ('18 the count starts again with every step that closes a day', [(S, DERIVE, DERIVE + '\n        if plan.request_limits && !closed_days.is_empty() { t.set_u16(plan.auth(a), auth::CYCLE_REQUESTS, 0); }')]),
 ('19 the close resets every account', [(S, RESET, 'for b in 0..plan.accounts { t.set_u16(plan.auth(b), auth::CYCLE_REQUESTS, 0); }')]),
 ('20 a later LIMIT_SET replaces the first', [(L, SET, 'if true {')]),
 ('21 a LIMIT_SET starts the count again', [(L, SET, 'slot.write(CYCLE_REQUESTS, [0; 2]); ' + SET)]),
 ('22 a LIMIT_SET needs an open account', [(L, SET, SET.replace(' {', ' && slot.0[0] == 1 {'))]),
 ('23 a second LIMIT_SET is dead-lettered', [(M, 'Verdict::Leg(leg) =>', 'Verdict::Leg(leg) if matches!(leg.kind, legs::Kind::LimitSet { .. }) && self.table[leg.slot as usize * 64 + 40..][..2] != [0; 2] => Outcome { dead_letter: Some(DeadLetter { reason: 11, op_index: 0 }), ..Outcome::default() },\n            Verdict::Leg(leg) =>')]),
 ('24 the limit starts with the requests of the window', [(L, PUT, PUT + ' let held = u16::from_le_bytes(slot.read(4)) - u16::from_le_bytes(slot.read(2)); slot.write(CYCLE_REQUESTS, held.min(requests).to_le_bytes());')]),
 ('25 the limit starts from window_next', [(L, PUT, PUT + ' let next: [u8; 2] = slot.read(4); slot.write(LIMIT_NEXT, next);')]),
 ('26 code 5 before the route', [(L, ROUTE, '    if !within && slot.0[0] == 1 { DECLINED_LIMIT } else if !routed {\n        DECLINED_NO_ROUTE\n    }')]),
 ('27 code 5 before the open account', [(L, OPEN, LIMIT + OPEN)]),
 ('28 funds before code 5', [(L, LIMIT + MONEY, MONEY + LIMIT)]),
 ('29 a refused request leaves no log entry', [(L, WRITE_LOG, f'if code != DECLINED_LIMIT {{ {WRITE_LOG} }}')]),
 ('30 a refused request leaves window_next', [(L, WRITE_NEXT, f'if within {{ {WRITE_NEXT} }}')]),
 ('31 a refused request has the code of the funds', [(L, 'DECLINED_LIMIT: u64 = 5', 'DECLINED_LIMIT: u64 = 2')]),
 ('32 a limit of 65,536 is accepted', [(R, U16, 'let requests = if amount == 65_536 { 65_535 } else { u16::try_from(amount).ok()? };')]),
 ('33 a limit of 0 is accepted', [(R, COMMON, '(1..=MAX_AMOUNT).contains(&amount) || (amount == 0 && plan.request_limits && fields.category_code() == 6)\n')]),
 ('34 the payload of a LIMIT_SET is not read', [(R, ZERO, 'return true.then_some(Leg {')]),
 ('35 a LIMIT_SET of the day before the range is dead-lettered', [(R, U16, U16 + ' if timestamp_ns < plan.open_ns + 86_400_000_000_000 { return None; }')]),
 ('36 a LIMIT_SET after END_OF_STREAM counts', [(M, END, '        if self.ended && record[20] != 6 {')]),
 ('37 limit_next is kept in 8 bits', [(L, NEXT, NEXT.replace('(request + 1) as u16', 'u16::from((request + 1) as u8)'))]),
 ('38 kind 6 is known to version 4', [(P, 'request_limits: params.rules_version >= 5', 'request_limits: params.rules_version >= 4')]),
 # own plants
 ('40 the count is reset at version 4', [(S, 'request_limits: params.rules_version >= 5', 'request_limits: params.rules_version >= 4')]),
 ('41 the reset only of accounts with a limit', [(S, RESET, 'if t.u16(plan.auth(a), 40) != 0 { ' + RESET + ' }')]),
 ('42 the close clears one byte of the count', [(S, RESET, 't.set_u8(plan.auth(a), auth::CYCLE_REQUESTS, 0);')]),
 ('43 a limit is stored in one byte', [(L, PUT, 'slot.write(REQUEST_LIMIT, (requests & 0xFF).to_le_bytes());')]),
 ('44 the limit is compared in one byte', [(L, SET, 'if slot.0[REQUEST_LIMIT] == 0 {')]),
 ('45 the limit goes to another account', [(L, APPLY, 'let start = if matches!(leg.kind, Kind::LimitSet { .. }) && leg.slot > 1 { start - 64 } else { start };\n    ' + APPLY)]),
 ('46 a LIMIT_SET to a LEDGER slot is accepted', [(R, ACC, 'if !plan.request_limits || (plan.account_of_auth(slot).is_none() && plan.account_of_ledger(slot).is_none()) { return None; }')]),
 ('47 a refusal holds the amount', [(L, 'if code != APPROVED {', 'if code != APPROVED && code != DECLINED_LIMIT {')]),
 ('48 a LIMIT_SET is emitted', [(L, 'limit_set(&mut slot, requests);\n            false', 'limit_set(&mut slot, requests);\n            true')]),
 ('49 version 6 is accepted', [(P, VER, VER.replace('5', '6'))]),
 ('50 version 5 is refused', [(P, VER, VER.replace('5', '4'))]),
 ('51 the term is not judged at version 5', [(P, 'params.rules_version >= 4 && !(1', 'params.rules_version == 4 && !(1')]),
 ('52 no hold ends at version 5', [(S, 'hold_term_s: (params.rules_version >= 4)', 'hold_term_s: (params.rules_version == 4)')]),
 ('53 no owed numbers at version 5', [(P, 'owed_numbers: params.rules_version >= 3', 'owed_numbers: [3, 4].contains(&params.rules_version)')]),
 ('54 a count above the limit is within it', [(L, 'cycle_requests >= request_limit', 'cycle_requests == request_limit')]),
 ('55 the reserved bytes 46 and 47 are written', [(L, PUT, PUT + ' slot.write(46, requests.to_le_bytes());')]),
]

def tag(name): return re.sub(r'\W+', '-', name)[:48]
def main():
    what, worktree, work = sys.argv[1:4]
    crate = os.path.join(worktree, 'gym/card-year/oracle')
    root = os.path.join(work, 'plants')
    if what == 'build':
        os.makedirs(root, exist_ok=True)
        link = os.path.join(root, 'third-model')
        if not os.path.lexists(link): os.symlink(os.path.join(worktree, 'gym/card-year/third-model'), link)
        for name, edits in PLANTS:
            d = os.path.join(root, 'crate')
            if os.path.isdir(os.path.join(root, 'bin', tag(name))) and '--again' not in sys.argv: continue
            shutil.rmtree(d, ignore_errors=True)
            shutil.copytree(crate, d)
            c = open(f'{d}/Cargo.toml').read()
            c = re.sub('edition.workspace = true', 'edition = "2021"', c)
            c = re.sub('version.workspace = true', 'version = "0.0.0"', c)
            c = re.sub('license.workspace = true\n', '', c)
            open(f'{d}/Cargo.toml', 'w').write(c + '\n[profile.test]\nopt-level = 1\n[workspace]\n')
            for path, old, new in edits:
                s = open(f'{d}/{path}').read()
                assert s.count(old) == 1, (name, s.count(old), old)
                open(f'{d}/{path}', 'w').write(s.replace(old, new))
            # The copy keeps the old file times, by which cargo would take the last plant's build for this one.
            for at, _, files in os.walk(d):
                for f in files: os.utime(os.path.join(at, f))
            r = subprocess.run(['cargo', 'test', '--no-run', '--manifest-path', f'{d}/Cargo.toml', '--target-dir', f'{root}/target'], capture_output=True, text=True)
            if r.returncode: sys.exit(f'{name}: does not build\n{r.stderr[-3000:]}')
            out = os.path.join(root, 'bin', tag(name))
            shutil.rmtree(out, ignore_errors=True); os.makedirs(out)
            for b in re.findall(r'Executable.*\((.*)\)', r.stderr):
                shutil.copy(b, os.path.join(out, re.sub(r'-[0-9a-f]{16}$', '', os.path.basename(b))))
            print('built', name, len(os.listdir(out)), flush=True)
    else:
        log = open(os.path.join(work, 'plants.log'), 'w')
        for name, _ in PLANTS:
            out = os.path.join(root, 'bin', tag(name)); red = []; passed = 0
            for b in sorted(os.listdir(out)):
                r = subprocess.run([os.path.join(out, b)], capture_output=True, text=True, cwd=crate)
                red += [f'{b}::{t}' for t in re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)]
                passed += int(re.search(r'(\d+) passed', r.stdout)[1])
            line = f'{name}: {"GREEN" if not red else "red"}, {len(red)} failed, {passed} passed'
            print(line, flush=True); print(line, *('    ' + t for t in red), sep='\n', file=log, flush=True)
main()
