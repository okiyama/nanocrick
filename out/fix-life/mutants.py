"""Plants one defect at a time in the worktree, runs the library tests named, restores the file.
Usage: mutants.py [name...]; run only with a clean worktree."""
import subprocess, sys
W = '/home/claude/nc/wt/fix-life'
P, A = 'gym/card-year/src/proof/rundir/process.rs', 'gym/card-year/src/proof/attack_cmd.rs'
M = {
 'drop-locks-before-removal': (P, 'let _held = lock_below(dir, waiting)?;', 'drop(lock_below(dir, waiting)?);', 'the_locks_are_still_held'),
 'no-rubbish-name': (A, '''        if rename(dir, &self.rubbish)? {
            clear()?;
        }
        Ok(())''', '''        ops.remove(dir).map_err(|e| io_error(dir, e))''', 'a_replay_stopped'),
 'look-without-mtime': (P, '(meta.len(), meta.mtime(), meta.mtime_nsec(), meta.ino())', '(meta.len(), 0, 0, meta.ino())', 'the_quiet_limit'),
 'look-without-inode': (P, '(meta.len(), meta.mtime(), meta.mtime_nsec(), meta.ino())', '(meta.len(), meta.mtime(), meta.mtime_nsec(), 0)', 'the_quiet_limit'),
 'look-without-size': (P, '(meta.len(), meta.mtime(), meta.mtime_nsec(), meta.ino())', '(0, meta.mtime(), meta.mtime_nsec(), meta.ino())', 'the_quiet_limit'),
 'look-ignores-lost-files': (P, 'if now == self.before {', 'if now.iter().all(|(p, l)| self.before.get(p) == Some(l)) {', 'the_quiet_limit'),
 'limit-by-clock': (P, 'self.still = if now == self.before { self.still + 1 } else { 0 };', 'self.still = if now == self.before { self.still.max(1).max(monotonic_raw_ns() / 1_000_000_000 % 1) } else { 0 };', 'the_quiet_limit'),
 'lock-after-start': (P, '    let lock = take_or_create(&path, waiting, dir)?;\n    let inherited', '    let lock = File::options().read(true).write(true).create(true).truncate(false).open(&path).map_err(|e| io_error(&path, e))?;\n    let inherited', 'a_life_is_not_even_started'),
 'any-file-counts': (P, 'Ok(named) => Ok((named.dev(), named.ino()) == (held.dev(), held.ino())),', 'Ok(named) => Ok(named.dev() == held.dev()),', 'a_lock_file_that_was_made_again'),
 'gone-file-counts': (P, 'Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),\n        Err(e) => Err(e),', 'Err(_) => Ok(true),', 'a_life_gets_the_lock'),
}
def sh(c): return subprocess.run(c, shell=True, cwd=W, capture_output=True, text=True)
assert not sh('git status --porcelain').stdout, 'worktree not clean'
for n in sys.argv[1:] or M:
    f, old, new, test = M[n]
    text = open(f'{W}/{f}').read(); assert text.count(old) == 1, n
    try:
        open(f'{W}/{f}', 'w').write(text.replace(old, new))
        r = sh(f'/home/claude/nc/bin/nc-cargo test -p nc-gym-card --lib -- {test}')
    finally:
        open(f'{W}/{f}', 'w').write(text)
    out = r.stdout + r.stderr
    built = 'test result:' in r.stdout
    print(n, '|', test, '|', 'NOT BUILT' if not built else 'caught' if r.returncode else 'SURVIVED', '|', next((l for l in out.splitlines() if ('error' in l if not built else 'panicked' in l)), ''), flush=True)
    if built and r.returncode:
        ls = out.splitlines(); i = next(i for i, l in enumerate(ls) if 'panicked' in l); print('   ', *ls[i+1:i+4], flush=True)
