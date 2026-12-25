"""Plants every defect at once in a copy of the tree (argument 1), each switched on by MUT=<name> at run time, so that
one build serves all. The table NAME -> test is in run-mutants.sh."""
import sys
R = sys.argv[1] + '/gym/card-year/src/proof/'
P, A = 'rundir/process.rs', 'attack_cmd.rs'
M = 'crate::proof::rundir::process::mutant'
E = [
 (P, '    let _held = lock_below(dir, waiting)?;', f'    let mut held = Some(lock_below(dir, waiting)?);\n    if {M}("drop-locks-before-removal") {{ held = None; }}\n    let _held = held;'),
 (P, '            found.insert(entry.path(), (meta.len(), meta.mtime(), meta.mtime_nsec(), meta.ino()));',
  f'''            let (mut l, mut t, mut n, mut i) = (meta.len(), meta.mtime(), meta.mtime_nsec(), meta.ino());
            if {M}("look-without-size") {{ l = 0; }}
            if {M}("look-without-mtime") {{ (t, n) = (0, 0); }}
            if {M}("look-without-inode") {{ i = 0; }}
            found.insert(entry.path(), (l, t, n, i));'''),
 (P, '        self.still = if now == self.before { self.still + 1 } else { 0 };',
  f'''        let mut same = now == self.before;
        if {M}("look-ignores-lost-files") {{ same = now.iter().all(|(p, l)| self.before.get(p) == Some(l)); }}
        if {M}("look-ignores-new-files") {{ same = self.before.iter().all(|(p, l)| now.get(p) == Some(l)); }}
        self.still = if same {{ self.still + 1 }} else {{ 0 }};
        if {M}("limit-by-clock") {{
            static SINCE: Mutex<Option<u64>> = Mutex::new(None);
            let mut since = SINCE.lock().unwrap();
            let time = monotonic_raw_ns();
            if !same || since.is_none() {{ *since = Some(time); }}
            self.still = (time - since.unwrap()) / 1_000_000_000;
        }}'''),
 (P, '    let lock = take_or_create(&path, waiting, dir)?;\n    let inherited',
  f'''    let unlocked = {M}("lock-after-start");
    let lock = if unlocked {{ File::options().read(true).write(true).create(true).truncate(false).open(&path).map_err(|e| io_error(&path, e))? }} else {{ take_or_create(&path, waiting, dir)? }};
    let inherited'''),
 (P, '    let held = file.metadata()?;\n    match', f'    let held = file.metadata()?;\n    if {M}("any-file-counts") {{ return Ok(true); }}\n    match'),
 (A, '        let mut clear = ||', f'        if {M}("no-rubbish-name") {{ return ops.remove(dir).map_err(|e| io_error(dir, e)); }}\n        let mut clear = ||'),
 (A, '        nc_conformance::cell::time_limit().map_err(ProofError::usage)?;', f'        if !{M}("limit-read-late") {{ nc_conformance::cell::time_limit().map_err(ProofError::usage)?; }}'),
]
for f, old, new in E:
    t = open(R + f).read(); assert t.count(old) == 1, (f, old); open(R + f, 'w').write(t.replace(old, new))
t = open(R + P).read()
a = 'fn io_error(path: &Path'; assert t.count(a) == 1
open(R + P, 'w').write(t.replace(a, 'pub(crate) fn mutant(name: &str) -> bool {\n    std::env::var("MUT").is_ok_and(|v| v == name)\n}\n\n' + a))
