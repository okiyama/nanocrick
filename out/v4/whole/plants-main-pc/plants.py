#!/usr/bin/env python3
"""Plants of the inspector of the whole. `build`: for each plant edit, build, copy the executables aside, restore.
`run` (under the machine lock): run what each plant should turn red. Needs its own clone; touches nothing else."""
import json, os, re, shutil, subprocess, sys, time
# Copy for the main PC: paths, a clean of both crates and git checks around every plant, a BASE build without a plant, steady-clock times.
W = '/home/julian/projects/cy-scratch/tmp.QyaASjsX26'
R, OUT = W + '/repo', W + '/plants'
CY = R + '/gym/card-year/'
LOG = '/home/julian/projects/nanocrick-notes/out/v4/whole/plants-main-pc/logs'
SET, ORA, CHK, CMP, EXP, PAR, TGT, GEN, REP = ('src/settle/settlement.rs', 'oracle/src/settle.rs', 'src/proof/check.rs', 'src/proof/compare.rs',
    'src/proof/compare/payments/expiry.rs', 'src/world/params.rs', 'src/world/mutate/targets.rs', 'src/world/generate.rs', 'src/proof/report_cmd.rs')
P_OVER = 'i64::from(second) - i64::from(approval.settled_s()) >= term;'
O_OVER = 'i64::from(now) - i64::from(confirmed_s) < term_s'
O_CLOSES = 'let closes_a_day = !closed_days.is_empty();'
P_CALL = 'if let (false, Some(hold_days)) = (closed.is_empty(), self.k.hold_days()) {'
# what runs: lib filters are substrings of test paths
PIPE = [('settle', []), ('attack', ['oracle'])]
BOTH = [('settle', []), ('oracle:lib', []), ('oracle:approval_life', []), ('oracle:approval_life_streams', []), ('attack', ['oracle']), ('agree', [])]
ORAC = [('oracle:lib', []), ('oracle:approval_life', []), ('oracle:approval_life_streams', []), ('attack', ['oracle'])]
CHECK = [('proof-check', []), ('lib', ['proof::check'])]
CMPR = [('lib', ['proof::compare']), ('attack', ['oracle'])]
WORLD = [('lib', ['world::']), ('world-gen', []), ('world-mutate', []), ('world-params', []), ('world-check', [])]
CLI = [('proof-core', []), ('lib', ['proof::cli', 'proof::report']), ('world-params', [])]
POST = 'approval.set_posted(amount);'
PLANTS = {
 'B1-CALENDAR-DAYS': (BOTH, [(SET, P_OVER, 'i64::from(second / DAY_S) - i64::from(approval.settled_s() / DAY_S) >= term / i64::from(DAY_S);'), (ORA, O_OVER, 'i64::from(now / 86_400) - i64::from(confirmed_s / 86_400) < term_s / 86_400')]),
 'B2-LATE-CAPPED': (BOTH, [(SET, 'let amount = approval.clearing_amount();', 'let amount = if approval.state() == state::EXPIRED { approval.clearing_amount().min(approval.request_amount()) } else { approval.clearing_amount() };'),
      (ORA, 'let clearing_amount = t.u32(slot, approval::CLEARING_AMOUNT);', 'let clearing_amount = if state == EXPIRED { t.u32(slot, approval::CLEARING_AMOUNT).min(request_amount) } else { t.u32(slot, approval::CLEARING_AMOUNT) };')]),
 'B3-SINGLE-DAY-STEPS': (BOTH, [(SET, P_CALL, P_CALL.replace('closed.is_empty()', 'closed.end - closed.start != 1')), (ORA, O_CLOSES, 'let closes_a_day = closed_days.len() == 1;')]),
 'B4-MINUTE-EARLY': (BOTH, [(SET, P_OVER, P_OVER.replace('>= term', '>= term - 60')), (ORA, O_OVER, O_OVER + ' - 60')]),
 'B5-NOT-WHILE-PAST-DUE': (BOTH, [(SET, 'if over && !is_due(&approval) {', 'if over && !is_due(&approval) && ledger.past_due() == 0 {'), (ORA, 'if t.u8(slot, approval::STATE) != OPEN ||', 'if t.u8(ledger, ledger::PAST_DUE) == 1 || t.u8(slot, approval::STATE) != OPEN ||')]),
 'P1-CALENDAR-DAYS': (PIPE, [(SET, P_OVER, 'i64::from(second / DAY_S) - i64::from(approval.settled_s() / DAY_S) >= term / i64::from(DAY_S);')]),
 'P2-SINGLE-DAY-STEPS': (PIPE, [(SET, P_CALL, P_CALL.replace('closed.is_empty()', 'closed.end - closed.start != 1'))]),
 'P3-TERM-IN-A-BYTE': (PIPE, [(SET, 'i64::from(hold_days) * i64::from(DAY_S)', 'i64::from(hold_days as u8) * i64::from(DAY_S)')]),
 'P4-LAST-REQUEST-MISSED': (PIPE, [(SET, 'for n in 0..self.k.approvals() {\n            let mut approval = self.approval(account, n);\n            // The second', 'for n in 0..self.k.approvals() - 1 {\n            let mut approval = self.approval(account, n);\n            // The second')]),
 'P5-NOT-WHILE-PAST-DUE': (PIPE, [(SET, 'if over && !is_due(&approval) {', 'if over && !is_due(&approval) && ledger.past_due() == 0 {')]),
 'P6-HOLDS-SET-TO-ZERO': (PIPE, [(SET, 'let released = i64::from(approval.hold());\n                ledger.set_confirmed_holds(ledger.confirmed_holds().wrapping_sub(released));', 'ledger.set_confirmed_holds(0);')]),
 'P7-OVER-AT-EQUAL': (PIPE, [(SET, 'let over = if amount > approval.request_amount()', 'let over = if amount >= approval.request_amount()')]),
 'P8-ONLY-ON-A-FULL-PASS': (PIPE, [(SET, P_CALL, P_CALL.replace('closed.is_empty()', 'closed.is_empty() || listed.is_some()'))]),
 'P9-LATE-NOT-IN-CYCLE': (PIPE, [(SET, 'ledger.set_cycle_purchases(ledger.cycle_purchases().wrapping_add(i64::from(amount)));', 'if approval.state() != state::EXPIRED { ledger.set_cycle_purchases(ledger.cycle_purchases().wrapping_add(i64::from(amount))); }')]),
 'O1-NOT-ON-THE-FIRST': (ORAC, [(ORA, O_CLOSES, 'let closes_a_day = !closed_days.is_empty() && civil(today).day_of_month != 1;')]),
 'O2-MINUTE-EARLY': (ORAC, [(ORA, O_OVER, O_OVER + ' - 60')]),
 'C1-V26-A-DAY-LATE': (CHECK, [(CHK, 'let over = ended - i128::from(term(c));', 'let over = ended - i128::from(term(c)) - 86_400;')]),
 'C2-V30-ONLY-FORWARD': (CHECK, [(CHK, 'to != state::OPEN || second == confirmed,', 'to != state::OPEN || second <= confirmed,')]),
 'C3-V27-ONE-WAY': (CHECK, [(CHK, 'f.require((a.flags() & flags::AFTER_END != 0) == late,', 'f.require(a.flags() & flags::AFTER_END == 0 || late,')]),
 'C4-V29-FROM-THE-HEADER': (CHECK, [(CHK, 'let end = confirmed + term(input.constants);', 'let end = confirmed + term(input.constants).min(7 * 86_400);')]),
 'K1-DEAF-TO-EXPIRED-SECOND': (CMPR, [(CMP, '.filter(|((a, b), _)| a != b).map(', '.filter(|((a, b), _)| a[..60] != b[..60] || a[48] != 4 && a != b).map(')]),
 'K2-LATE-ROWS-DROPPED': (CMPR, [(EXP, 'for &(at, slot, approval, ledger, open_to_buy) in example.rows {', 'for &(at, slot, approval, ledger, open_to_buy) in example.rows.iter().filter(|row| row.2[4] & 4 == 0) {')]),
 'K3-HOSTILE-EXPIRY-MISSING': (CMPR, [(CMP, '"fees", "hostile-fees", "expiry", "hostile-expiry"]', '"fees", "hostile-fees", "expiry"]')]),
 'W1-TERM-FROM-THE-DAY-BEFORE': (WORLD, [(PAR, 'confirmed.div_ceil(a_day)', '(confirmed / a_day)')]),
 'W2-UNCLEARED-BY-DAY': (WORLD, [(GEN, 'u64::from(attempt.candidate)];\n    params.rules.holds()', '0];\n    params.rules.holds()')]),
 'W3-SHARE-OF-A-PROMPT': (WORLD, [(GEN, 'if is_never_cleared(params, &attempt) {\n                        counts.approvals_never_cleared += 1;', 'if is_never_cleared(params, &attempt) {\n                        counts.approvals_never_cleared += u64::from(n > 0);')]),
 'L1-REPORT-FLAGS-OF-3': (CLI, [(REP, 'flags_of(constants.rules_version())', 'flags_of(constants.rules_version().min(3))')]),
 'L2-VERSION-4-RESETS-THE-TERM': (CLI, [(PAR, 'self.rules.holds().cloned().unwrap_or_default()', 'HoldParams::default()')]),
}
_all = []
for _need, _ in PLANTS.values(): _all += [x for x in _need if x not in _all]
PLANTS['BASE'] = ([x for x in _all if not (x[0] == 'lib' and x[1])] + [('lib', [])], [])
def git(*a): return subprocess.run(['git', *a], cwd=R, capture_output=True, text=True, check=True).stdout
ENV = dict(os.environ, CARGO_BUILD_JOBS=os.environ.get('JOBS', '2'), PATH=os.environ['HOME'] + '/.cargo/bin:' + os.environ['HOME'] + '/micromamba/envs/nc-tools/bin:' + os.environ['PATH'])
def build(name):
    need, edits = PLANTS[name]
    saved = {}; began = time.monotonic(); compiled = set()
    assert git('status', '--porcelain') == '', 'the tree is not clean'
    subprocess.run(['cargo', 'clean', '-p', 'nc-gym-card', '-p', 'nc-gym-card-oracle'], cwd=R, env=ENV, check=True, capture_output=True)
    try:
        for f, old, new in edits:
            t = open(CY + f).read()
            saved.setdefault(f, t)
            assert t.count(old) == 1, (name, f, t.count(old))
            open(CY + f, 'w').write(t.replace(old, new))
        d = f'{OUT}/{name}'; os.makedirs(d, exist_ok=True)
        open(f'{LOG}/{name}.diff', 'w').write(git('diff', '--stat') + git('diff'))
        args = {}
        for what, _ in need:
            if what in ('attack', 'agree'): continue
            pkg, t = ('nc-gym-card-oracle', what[7:]) if what.startswith('oracle:') else ('nc-gym-card', what)
            args.setdefault(pkg, []).extend(['--lib'] if t == 'lib' else ['--test', t])
        for cmd in [['cargo', 'test', '-p', p, '--no-run'] + a for p, a in args.items()] + [['cargo', 'build', '-p', 'nc-gym-card']]:
            r = subprocess.run(['nice', '-n', '10'] + cmd + ['--message-format=json'], cwd=R, env=ENV, capture_output=True, text=True)
            if r.returncode:
                errs = [json.loads(l)['message']['rendered'] for l in r.stdout.splitlines() if '"level":"error"' in l]
                print(name, 'DOES NOT BUILD', (errs or [r.stderr[-500:]])[0][:700], flush=True); return
            for l in r.stdout.splitlines():
                m = json.loads(l)
                if m.get('reason') == 'compiler-artifact' and m.get('executable') and '/card-year' in m['manifest_path']:
                    o = 'oracle:' if '/oracle/' in m['manifest_path'] else ''
                    k = m['target']['name']
                    if not m['profile']['test']: k = 'BIN'
                    elif 'lib' in m['target']['kind']: k = 'lib'
                    shutil.copy2(m['executable'], f'{d}/{o}{k}')
                if m.get('reason') == 'compiler-artifact' and '/card-year' in m['manifest_path'] and not m['fresh']: compiled.add(m['manifest_path'].split('/gym/')[1] + ':' + m['target']['name'])
        print(name, 'built', f'{time.monotonic() - began:.0f} s', 'compiled:', sorted(compiled), flush=True)
    finally:
        for f, t in saved.items(): open(CY + f, 'w').write(t)
        assert git('status', '--porcelain') == '' and git('diff', '--stat') == '', 'not restored'
def run(name):
    need, _ = PLANTS[name]; d = f'{OUT}/{name}'
    os.makedirs(LOG, exist_ok=True)
    shutil.copy2(d + '/BIN', R + '/target/debug/card-year')
    for what, flt in need:
        x = f'{d}/{what}'; cwd = CY + ('oracle' if what.startswith('oracle:') else '')
        env = dict(ENV, CARGO_MANIFEST_DIR=cwd)
        if what == 'attack': cmd, cwd = [d + '/BIN', 'attack', *flt, '--scale', 'fast'], d
        elif what == 'agree':
            shutil.rmtree(d + '/e', ignore_errors=True)
            cmd, cwd = ['sh', '-c', f'{d}/BIN run --world expiry --dir e --check-invariants; echo "RUN $?"; {d}/BIN compare e; echo "COMPARE $?"'], d
        else: cmd = [x, '--test-threads', '8', *flt]
        t0 = time.monotonic()
        try:
            r = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=900)
            out, rc = r.stdout, r.returncode
        except subprocess.TimeoutExpired as e: out, rc = (e.stdout or b'').decode(errors='replace'), 'TIMEOUT'
        open(f'{LOG}/{name}.{what.replace(":", "_")}.log', 'w').write(out)
        failed = sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', out, re.M)))
        ok = re.findall(r'test result: .*', out)
        tail = ' | '.join(l for l in out.splitlines() if re.match(r'(RUN|COMPARE) ', l)) if what == 'agree' else (out.strip().splitlines() or [''])[-1][:200]
        print(f'{name:30} {what:28} exit {rc} {"RED" if rc else "green"} {len(failed)} {failed[:4]} {ok[:1] or tail} {time.monotonic() - t0:.1f} s', flush=True)
names = [n for n in PLANTS if not sys.argv[2:] or n in sys.argv[2:]]
if sys.argv[1] == 'build':
    for n in names: build(n)
else:
    # One turn under the lock takes as many plants, not run yet, as fit into 14 minutes.
    began = time.monotonic()
    for n in sorted(PLANTS, key=lambda n: ('BASE' != n, 'BCPKOLW'.index(n[0]))):
        if os.path.exists(f'{LOG}/{n}.done') or time.monotonic() - began > 1200: continue
        run(n); open(f'{LOG}/{n}.done', 'w').close()
