#!/usr/bin/env python3
"""Wrong versions of the version 4 oracle: which of its own tests turn red, and does compare.py see them?

  plants_v4.py build CLONE AUTHOR_PLANTS.py WORKDIR   copies the crate (with examples/oracle_runner.rs) per plant and builds tests and runner
  plants_v4.py test  CLONE AUTHOR_PLANTS.py WORKDIR   runs the tests; start it under the machine lock
  plants_v4.py diff  CLONE AUTHOR_PLANTS.py WORKDIR DIR   runs each runner on DIR/in.bin and counts the streams on which its output differs from DIR/out.bin

`A..` are plants of the author's list, `M..` the model's misreadings that are not on it, `I..` my own. ONLY=regex in the environment takes a part of the list. DIR/out.bin must be of the unchanged oracle and compared with the model already."""
import sys, os, re, shutil, struct, subprocess
CHOSEN = ('02', '08', '11', '14', '16', '22', '31', '32')
def author(path):
    ns = {'__name__': 'author'}; src = open(path).read(); exec(compile(src[:src.rindex('\nmain()')], path, 'exec'), ns); return ns
def plants(ns):
    S, TEST, CALL, LOOP, RELEASE, SET, LATE = (ns[k] for k in ('S', 'TEST', 'CALL', 'LOOP', 'RELEASE', 'SET', 'LATE'))
    r = [('control', [])] + [('A' + n, e) for n, e in ns['PLANTS'] if n[:2] in CHOSEN]
    term = lambda new: [(S, TEST, new)]; diff = 'i64::from(now) - i64::from(confirmed_s)'
    r += [('M a day early', term(diff + ' < term_s - 86_400')), ('M a day late', term(diff + ' < term_s + 86_400')), ('M day numbers', term('i64::from(now / 86_400) - i64::from(confirmed_s / 86_400) < term_s / 86_400')),
          ('M seven always', term(diff + ' < term_s.min(604_800).max(604_800)')), ('M becomes DECLINED', [(S, RELEASE, RELEASE.replace('EXPIRED', 'DECLINED'))]),
          ('M released twice', [(S, RELEASE, RELEASE + '\n    t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));')]),
          ('M one a step in the table', [(S, '    for a in 0..plan.accounts {\n        close_window(', '    let mut one = false;\n    for a in 0..plan.accounts {\n        close_window('), (S, 'if let Some(term_s) = term_s {', 'if let Some(term_s) = term_s.filter(|_| !one) {'), (S, CALL, 'let was = t.u8(slot, approval::STATE);\n' + CALL + '\none = was == OPEN && t.u8(slot, approval::STATE) == EXPIRED;')]),
          ('M late clearing not posted', [(S, 'if legs & CLEARING_RECEIVED != 0 && t.u32(slot, approval::POSTED) == 0 {', 'if legs & CLEARING_RECEIVED != 0 && t.u32(slot, approval::POSTED) == 0 && t.u8(slot, approval::STATE) != EXPIRED {')]),
          ('M never', [(S, CALL, CALL.replace('expire(', 'if false { expire(').replace(';', '; }'))])]
    r += [('I the release takes request_amount, not hold', [(S, '    let hold = t.u32(slot, approval::HOLD);\n    t.add_i64(ledger, ledger::CONFIRMED_HOLDS, -i64::from(hold));\n    t.set_u32(slot, approval::HOLD, 0);\n    t.set_u8(slot, approval::STATE, EXPIRED);', '    let hold = t.u32(slot, approval::REQUEST_AMOUNT);\n' + RELEASE)]),
          ('I no expiry in a step that closes a cycle', [(S, 'if let Some(term_s) = term_s {', 'if let Some(term_s) = term_s.filter(|_| !closed_days.iter().any(|d| d.day_of_month as u8 == t.u8(plan.auth(a), auth::CYCLE_DAY))) {')]),
          ('I no expiry in a step that closes several days', [(S, 'plan.hold_term_s.filter(|_| closes_a_day)', 'plan.hold_term_s.filter(|_| closes_a_day && closed_days.len() == 1)')]),
          ('I a late clearing is missing in cycle_purchases', [(S, '        t.add_i64(ledger, ledger::CYCLE_PURCHASES, i64::from(clearing_amount));', '        if state != EXPIRED { t.add_i64(ledger, ledger::CYCLE_PURCHASES, i64::from(clearing_amount)); }')]),
          ('I the difference without its sign', term('i64::from(now.abs_diff(confirmed_s)) < term_s')),
          ('I the term in eight bits', [(S, 'i64::from(params.hold_days) * SECONDS_PER_DAY as i64', 'i64::from(params.hold_days as u8) * SECONDS_PER_DAY as i64')]),
          ('I the last request number never expires', [(S, 'if let Some(term_s) = term_s {', 'if let Some(term_s) = term_s.filter(|_| n + 1 < plan.approvals) {')]),
          ('I a late clearing of exactly the amount counts as above it', [(S, LATE, 'EXPIRED => (EXPIRED, AFTER_END | if clearing_amount >= request_amount { OVER_CLEARED } else { 0 }),')]),
          ('I a late clearing raises purchase_count of the last cut statement', [(S, '            settle_approval(&mut t, slot, ledger, settled_s);', """            let was = t.u32(slot, approval::POSTED);
            settle_approval(&mut t, slot, ledger, settled_s);
            if was == 0 && t.u8(slot, approval::FLAGS) & AFTER_END != 0 {
                if let Some(z) = plan.last_statement(a, t.u16(ledger, ledger::CYCLES_CLOSED)) { t.add_u16(z, statement::PURCHASE_COUNT, 1); }
            }""")]),
          ('I an expiry raises purchase_count of the last cut statement', [(S, CALL, 'let was = t.u8(slot, approval::STATE);\n' + CALL + """
                if was == OPEN && t.u8(slot, approval::STATE) == EXPIRED {
                    if let Some(z) = plan.last_statement(a, t.u16(ledger, ledger::CYCLES_CLOSED)) { t.add_u16(z, statement::PURCHASE_COUNT, 1); }
                }""")]),
          ('E a difference that stops at 0 (right for every table)', term('i64::from(now.saturating_sub(confirmed_s)) < term_s'))]
    return r
tag = lambda n: re.sub(r'\W+', '-', n)[:60]
def main():
    what, clone, ap, work = sys.argv[1:5]; ns = author(ap); crate = clone + '/gym/card-year/oracle'; P = [x for x in plants(ns) if re.search(os.environ.get('ONLY', ''), x[0])]
    if what == 'build':
        for name, edits in P:
            d = work + '/crate'; shutil.rmtree(d, ignore_errors=True); shutil.copytree(crate, d); c = open(d + '/Cargo.toml').read()
            c = c.replace('edition.workspace = true', 'edition = "2021"').replace('version.workspace = true', 'version = "0.0.0"').replace('license.workspace = true\n', '')
            open(d + '/Cargo.toml', 'w').write(c + '\n[profile.test]\nopt-level = 1\n[profile.dev]\nopt-level = 1\n[workspace]\n')
            for path, old, new in edits:
                s = open(f'{d}/{path}').read(); assert s.count(old) == 1, (name, s.count(old), old); open(f'{d}/{path}', 'w').write(s.replace(old, new))
            for at, _, fs in os.walk(d):
                for f in fs: os.utime(os.path.join(at, f))
            out = work + '/bin/' + tag(name); shutil.rmtree(out, ignore_errors=True); os.makedirs(out); base = ['--manifest-path', d + '/Cargo.toml', '--target-dir', work + '/target']
            r = subprocess.run(['cargo', 'test', '--no-run'] + base, capture_output=True, text=True)
            if r.returncode: sys.exit(f'{name}: does not build\n{r.stderr[-3000:]}')
            for b in re.findall(r'Executable.*\((.*)\)', r.stderr): shutil.copy(b, out + '/' + re.sub(r'-[0-9a-f]{16}$', '', os.path.basename(b)))
            r = subprocess.run(['cargo', 'build', '--example', 'oracle_runner'] + base, capture_output=True, text=True); assert not r.returncode, r.stderr[-2000:]
            os.makedirs(out + '/runner'); shutil.copy(work + '/target/debug/examples/oracle_runner', out + '/runner/'); print('built', name, flush=True)
    elif what == 'test':
        for name, _ in P:
            out = work + '/bin/' + tag(name); red = []; passed = 0
            for b in sorted(f for f in os.listdir(out) if f != 'runner'):
                r = subprocess.run([out + '/' + b], capture_output=True, text=True, cwd=crate); red += [f'{b}::{t}' for t in re.findall(r'^test (\S+) \.\.\. FAILED', r.stdout, re.M)]; passed += int(re.search(r'(\d+) passed', r.stdout)[1])
            print(f'{name}: {"red" if red else "GREEN"}, {len(red)} failed, {passed} passed', *('    ' + t for t in red), sep='\n', flush=True)
    else:
        d = sys.argv[5]; b = open(d + '/in.bin', 'rb').read(); n, = struct.unpack_from('<I', b); heads = []; o = 4
        for _ in range(n): h = struct.unpack_from('<13I', b, o); heads.append(h); o += 52 + 128 * h[9]
        def cut(x):
            o = 0; r = []
            for h in heads:
                o0 = o; ok = x[o + 4]; k, = struct.unpack_from('<I', x, o + 5); o += 9
                if ok:
                    for _ in range(h[9]): c, = struct.unpack_from('<I', x, o + 8); o += 12 + 68 * c + 28 * (h[1] + 1)
                else: o += k
                r.append(x[o0:o])
            assert o == len(x); return r
        good = cut(open(d + '/out.bin', 'rb').read())
        for name, _ in P:
            subprocess.run([work + '/bin/' + tag(name) + '/runner/oracle_runner', d + '/in.bin', work + '/p.bin'], check=True); x = cut(open(work + '/p.bin', 'rb').read())
            low = sum(a != b and h[6] < 4 for a, b, h in zip(good, x, heads)); print(f'{name}: {sum(a != b for a, b in zip(good, x))} of {n} streams differ, {low} of them at versions 1 to 3', flush=True)
main()
