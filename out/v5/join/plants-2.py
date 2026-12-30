#!/usr/bin/env python3
"""plants.py build CLONE OUT | run CLONE OUT : wrong programs over the joining step. `build` makes the test programs of
every plant (no test runs); `run` runs them one after the other and says which tests failed. Needs the lock for `run`."""
import json, os, re, shutil, subprocess, sys
G = 'gym/card-year/'
C, PC = 'change', 'proof-core change::'
P = [  # id, what, file, old, new, test programs with a filter
 ('J01', 'version 3 is admitted to a stream of 5', 'src/run/change.rs', 'manifest_version == AFTER && options.apply_version == Some(BEFORE)', 'manifest_version == AFTER && options.apply_version.is_some_and(|v| v < AFTER)', [C, PC]),
 ('J02', 'version 4 without a stop is not refused', 'src/run/change.rs', '&& options.stop_at_epoch.is_none() && !options.unchecked_change', '&& options.stop_at_epoch.is_none() && false', [C]),
 ('J03', 'a limit whose CRC is wrong does not count before the stop', 'src/run/change.rs', '&& record.category_code == RecordKind::LimitSet.code()', '&& record.category_code == RecordKind::LimitSet.code() && crate::wire::record::is_sealed(&record)', [C]),
 ('J04', 'a stop at a CHECKPOINT that the host refuses passes', 'src/run/change.rs', 'if host.accept(&record) == Some(status::CHECKPOINT) && record.sequence_id == stop', 'if { host.accept(&record); record.status_flag == status::CHECKPOINT } && record.sequence_id == stop', [C]),
 ('J05', 'an unchecked change lifts the refusal of a stop at no barrier too', 'src/run/change.rs', '        if read < bytes.len() {\n', '        if read < bytes.len() && options.unchecked_change { return Ok(()); }\n        if read < bytes.len() {\n', [C]),
 ('J06', 'the constants of a first part have another tag', 'src/run/constants.rs', 'rules_version, ..*constants.params() }', 'rules_version, run_tag: constants.params().run_tag ^ 1, ..*constants.params() }', [C]),
 ('J07', 'settlement gets version 5, the operators version 4', 'src/run/assemble.rs', 'Settlement::with_source(constants, source)', 'Settlement::with_source(super::run_constants(manifest)?, source)', [C, PC]),
 ('J08', 'a run past its stop stands at it', 'src/run/start.rs', 'newest.is_some() && newest == options.stop_at_epoch', 'newest.is_some() && newest >= options.stop_at_epoch', [C, PC]),
 ('J09', 'a life does not say that it applied version 4', 'src/proof/probe.rs', 'self.writer()?.life(line, applied)', 'self.writer()?.life(line, applied.filter(|_| false))', [PC]),
 ('J10', 'every life says which version it applied', 'src/proof/probe.rs', 'let applied = Some(self.constants.rules_version()).filter(|version| *version != self.manifest.rules_version());', 'let applied = Some(self.constants.rules_version());', [PC]),
 ('J11', 'the applied line may stand anywhere', 'src/proof/epochs.rs', 'if before == Some(applied.life) && admits', 'if { let _ = before; true } && admits', [PC]),
 ('J12', 'the applied line may name any version', 'src/proof/epochs.rs', 'version == change::BEFORE && Manifest', 'version > 0 && Manifest', [PC]),
 ('J13', 'the count of requests refused at the limit is not printed', 'src/proof/digest.rs', 'if rules_version >= 5 { &ALL } else { &BELOW_5 }', 'if rules_version > 5 { &ALL } else { &BELOW_5 }', [PC]),
 ('J14', 'version 3 names the state of version 4', 'src/proof/digest.rs', 'if rules_version >= 4 { &ALL } else { &ALL[..4] }', 'if rules_version >= 3 { &ALL } else { &ALL[..4] }', [PC]),
 ('J15', 'a first part is asked for its barrier again and starts', 'src/proof/run_cmd.rs', 'if stands_at_stop(dir, options).map_err(explain)? {', 'if stands_at_stop(dir, options).map_err(explain)? && options.unchecked_change {', [PC]),
 ('J16', 'a change is taken beside --fresh', 'src/proof/run_cmd.rs', '("--fresh", args.fresh),', '("--fresh", false),', [PC]),
 ('J17', 'the partition is judged by the version of the manifest', 'src/proof/run_cmd.rs', 'Ok(manifest) => change::applied_version(manifest.rules_version(), &options)?,', 'Ok(manifest) => { change::applied_version(manifest.rules_version(), &options)?; manifest.rules_version() }', [PC]),
 ('J18', 'a first part to the end is held to the numbers of version 5', 'src/proof/run_cmd.rs', 'let partial = options.stop_at_epoch.is_some() ||', 'let partial = options.stop_at_epoch.is_some() || false &&', [PC]),
 ('J19', 'a life drops the version it is told', 'src/proof/life.rs', 'apply_version: args.apply_rules,', 'apply_version: args.apply_rules.filter(|v| *v == 5),', [PC]),
 ('J20', 'a life at its barrier starts again', 'src/proof/life.rs', 'if options.apply_version.is_some() && stands_at_stop(dir, options)? {', 'if options.apply_version == Some(5) && stands_at_stop(dir, options)? {', [PC]),
 ('J21', 'a kill plan of version 5 draws from the partitions of three', 'src/proof/schedule.rs', 'if rules_version >= 5 { &of_four } else { &of_three }', 'if rules_version > 5 { &of_four } else { &of_three }', ['proof-schedule', PC]),
 ('J22', 'the finishing life after explicit plans has three operators', 'src/proof/schedule.rs', 'PlanTopology::of(rules_version)', 'PlanTopology::of(rules_version.min(4))', ['proof-schedule', PC]),
 ('J23', 'the reference of a kill run has three operators', 'src/proof/parent.rs', 'PlanTopology::of(self.rules_version)', 'PlanTopology::of(1)', [PC]),
 ('J24', 'the default name leaves the version out above 2', 'src/proof/rundir.rs', 'if version >= 2 {', 'if version == 2 {', ['proof-core versions::']),
 ('J25', 'the output leaves the version out above 2', 'src/proof/digest.rs', 'if self.rules_version >= 2 {', 'if self.rules_version == 2 {', [PC]),
 ('J26', 'the process that has been told no version applies 4', 'src/run/change.rs', 'asked => Ok(asked.unwrap_or(manifest_version)),', 'asked => Ok(asked.unwrap_or(manifest_version.min(BEFORE))),', [C]),
 ('J27', 'the order of the refusals: the partition before the missing stop', 'src/run/inputs.rs', '    change::check_stop_is_given(manifest.rules_version(), options)?;\n    options.fits(applied)?;\n', '    options.fits(applied)?;\n    change::check_stop_is_given(manifest.rules_version(), options)?;\n', [C]),
 ('W1', 'first day of the limits cut to 255', 'src/world/generate.rs', 'let day = u64::from(settings.request_limit_first_day)', 'let day = u64::from(settings.request_limit_first_day as u8)', ['lib payments::limits::']),
 ('W2', 'a limit in the last millisecond counts as beyond', 'src/world/generate.rs', 'if at_ms < end {', 'if at_ms + 1 < end {', ['lib payments::limits::']),
 ('W3', 'W6 passes over a limit between TICK and CHECKPOINT', 'src/world/check.rs', '            (None, RecordClass::Checkpoint) | (Some(_), _) => false,', '            (Some(_), RecordClass::Data(RecordKind::LimitSet)) => true,\n            (None, RecordClass::Checkpoint) | (Some(_), _) => false,', ['world-check']),
 ('W4', 'W7 passes over a limit behind the end', 'src/world/check.rs', 'let mut holds = self.counts.end_of_stream == 0;', 'let mut holds = self.counts.end_of_stream == 0 || class == RecordClass::Data(RecordKind::LimitSet);', ['world-check']),
 ('I45', 'check-stream lets the fields of a LIMIT_SET pass', 'src/world/check.rs', 'RecordClass::Data(RecordKind::LimitSet) => is_normal && r.payload == [0; 64],', 'RecordClass::Data(RecordKind::LimitSet) => true,', ['world-check']),
 ('I46', 'check-stream takes a LIMIT_SET on any slot', 'src/world/check.rs', '        if matches!(kind, RecordKind::AccountOpen | RecordKind::LimitSet) {', '        if kind == RecordKind::LimitSet { return true; }\n        if matches!(kind, RecordKind::AccountOpen | RecordKind::LimitSet) {', ['world-check']),
 ('C0', 'control: nothing is changed', 'src/run/change.rs', 'pub(crate) struct Host', 'pub(crate) struct Host', [C, PC, 'proof-schedule', 'lib payments::limits::', 'world-check', 'proof-core versions::']),
]
ENV = dict(os.environ, CARGO_BUILD_JOBS='4')
def program(t): return t.split(' ')[0]
def build(clone, out):
    os.makedirs(out, exist_ok=True)
    for (i, what, f, old, new, tests) in P:
        if i not in ('J24', 'W1', 'W2', 'C0'): continue
        d = f'{out}/{i}'
        if not tests or os.path.exists(f'{d}/done'): continue
        path = f'{clone}/{G}{f}'; text = open(path).read()
        if text.count(old) < 1: print(i, 'NO PLACE'); continue
        open(path, 'w').write(text.replace(old, new, 1))
        try:
            wanted = sorted({program(t) for t in tests})
            args = sum([['--lib'] if w == 'lib' else ['--test', w] for w in wanted], [])
            r = subprocess.run(['cargo', 'test', '-p', 'nc-gym-card', '--no-run', '--message-format=json', *args], cwd=clone, env=ENV, capture_output=True, text=True)
            if r.returncode: print(i, 'DOES NOT COMPILE'); open(f'{out}/{i}.err', 'w').write(r.stdout[-6000:] + r.stderr[-3000:]); continue
            os.makedirs(d, exist_ok=True)
            for line in r.stdout.splitlines():
                m = json.loads(line)
                if m.get('reason') == 'compiler-artifact' and m.get('executable'):
                    n = m['target']['name']
                    if m['target']['kind'] == ['lib']: n = 'lib'
                    if n in wanted or n == 'card-year': shutil.copy(m['executable'], f'{d}/{n}')
                    if n == 'card-year': open(f'{out}/exe', 'w').write(m['executable'])
            open(f'{d}/done', 'w').write('')
            print(i, 'built', sorted(os.listdir(d)), flush=True)
        finally:
            open(path, 'w').write(text)
def run(clone, out):
    exe = open(f'{out}/exe').read()
    for (i, what, f, old, new, tests) in P:
        if i not in ('J24', 'W1', 'W2', 'C0'): continue
        d = f'{out}/{i}'
        if not os.path.exists(f'{d}/done'): continue
        if os.path.exists(f'{d}/card-year'): shutil.copy(f'{d}/card-year', exe + '.new'); os.replace(exe + '.new', exe)
        failed, ran = [], 0
        for t in tests:
            w, *flt = t.split(' ')
            try: r = subprocess.run([f'{d}/{w}', *flt], cwd=f'{clone}/{G}', env=ENV, capture_output=True, text=True, timeout=900)
            except subprocess.TimeoutExpired: failed.append(f'{w}: TIMEOUT'); continue
            open(f'{d}.{w}.log', 'w').write(r.stdout + r.stderr)
            failed += [f'{w}: {n}' for n in re.findall(r'^test (\S+).* \.\.\. FAILED', r.stdout, re.M)]
            ran += sum(int(n) for n in re.findall(r'(\d+) passed', r.stdout))
        print(f'{i}\t{what}\t{"CAUGHT" if failed else "SURVIVED"}\t{ran} passed\t{"; ".join(failed)}', flush=True)
{'build': build, 'run': run}[sys.argv[1]](*sys.argv[2:4])
