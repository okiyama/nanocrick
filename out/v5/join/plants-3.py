#!/usr/bin/env python3
"""plants-3.py build|run SCRATCH: the plants of the follow-up. SCRATCH holds p (a clone), tests.patch and all.patch."""
import json, os, re, shutil, subprocess, sys
S = sys.argv[2]; C = S + '/p'; G = 'gym/card-year/'
F = 'src/run/change.rs'; ST = 'src/run/start.rs'; RC = 'src/proof/run_cmd.rs'
P = [
 ('U0', 'the code before the hook (the new test of PROOF-1318 is red)', None, '', ''),
 ('C0', 'control', None, '', ''),
 ('P02', 'a CHECKPOINT whose epoch does not rise is accepted', F, 'last_committed_epoch: self.accepted }', 'last_committed_epoch: 0 }'),
 ('P04', 'only the first 2,048 records are searched', F, 'if read < bytes.len() {', 'if read <= bytes.len() {'),
 ('P05', 'a stop in a gap of the epoch ids passes', F, 'record.sequence_id == stop {', 'record.sequence_id >= stop {'),
 ('P19', 'a first part does not compare its files', RC, '    ops.stream_run(dir);\n    vouch(dir, &begun, options, &finished, || Ok(image::newest(dir)?.map(|(_, image)| image.header)))?;\n    Ok((Some', '    ops.stream_run(dir);\n    Ok((Some'),
 ('S1', 'a second part changes a byte of the older image as it starts', ST, '    let (source, observation) =', '    if options.apply_version.is_none() && images == super::Images::Valid { let p = dir.join("sp.a"); let q = dir.join("sp.b"); if let (Ok(a), Ok(b)) = (nanocrick::savepoint::verify(&p), nanocrick::savepoint::verify(&q)) { let old = if a.epoch_id < b.epoch_id { p } else { q }; let mut x = std::fs::read(&old).unwrap(); x[5000] ^= 1; std::fs::write(&old, x).unwrap(); } }\n    let (source, observation) ='),
 ('S2', 'the restore changes one byte of the table (planted in the engine, in the scratch clone only)', '../../crates/nanocrick-core/src/savepoint.rs', '        state.load(slot_bytes);', '        state.load(slot_bytes); let mut x = state.read_slot(0); x[63] ^= 1; state.write_slot(0, &x);'),
]
P = [p for p in P if len(sys.argv) < 4 or p[0] in sys.argv[3:]]  # ids may be named
ENV = dict(os.environ, CARGO_BUILD_JOBS='4', PATH=os.path.expanduser('~/.cargo/bin') + ':' + os.environ['PATH'])
def git(*a): subprocess.run(['git', '-C', C, *a], check=True)
if sys.argv[1] == 'build':
    for (i, what, f, old, new) in P:
        git('checkout', '-q', '--', '.'); git('apply', S + ('/tests.patch' if i == 'U0' else '/all.patch'))
        if f:
            t = open(f'{C}/{G}{f}').read(); assert t.count(old) == 1, (i, t.count(old)); open(f'{C}/{G}{f}', 'w').write(t.replace(old, new))
        r = subprocess.run(['cargo', 'test', '-p', 'nc-gym-card', '--no-run', '--message-format=json', '--test', 'change', '--test', 'proof-core'], cwd=C, env=ENV, capture_output=True, text=True)
        if r.returncode: print(i, 'DOES NOT COMPILE', r.stderr[-1500:]); continue
        os.makedirs(f'{S}/b/{i}', exist_ok=True)
        for l in r.stdout.splitlines():
            m = json.loads(l)
            if m.get('executable') and m['target']['name'] in ('change', 'proof-core', 'card-year'):
                shutil.copy(m['executable'], f"{S}/b/{i}/{m['target']['name']}")
                if m['target']['name'] == 'card-year': open(f'{S}/exe', 'w').write(m['executable'])
        print(i, 'built', sorted(os.listdir(f'{S}/b/{i}')), flush=True)
else:
    for (i, what, *_ ) in P:
        exe = open(f'{S}/exe').read(); shutil.copy(f'{S}/b/{i}/card-year', exe + '.new'); os.replace(exe + '.new', exe)
        failed, ran = [], 0
        for w, flt in (('change', []), ('proof-core', ['change::'])):
            r = subprocess.run([f'{S}/b/{i}/{w}', *flt], cwd=f'{C}/{G}', env=ENV, capture_output=True, text=True, timeout=600)
            failed += [f'{w}: {n}' for n in re.findall(r'^test (\S+).* \.\.\. FAILED', r.stdout, re.M)]; ran += sum(map(int, re.findall(r'(\d+) passed', r.stdout)))
            open(f'{S}/b/{i}.{w}.log', 'w').write(r.stdout + r.stderr)
        print(i, what, 'RED' if failed else 'GREEN', f'{ran} passed', '; '.join(failed), sep='\t', flush=True)
