#!/usr/bin/env python3
"""Plants defects of the search in export_cmd.rs behind NC_PLANT=<name>. Usage: plants6.py <worktree>. Undo: git checkout -- gym/card-year/src
With --check nothing is written: it only shows that every place to change is found once."""
import sys
f = sys.argv[1] + '/gym/card-year/src/proof/export_cmd.rs'
t = open(f).read()


def sub(a, b):
    global t
    assert t.count(a) == 1, (a, t.count(a))
    t = t.replace(a, b)


sub('/// The longest chain of links', 'fn planted(name: &str) -> bool {\n    std::env::var("NC_PLANT").is_ok_and(|p| p == name)\n}\n\n/// The longest chain of links')
# The exception for DIR: what this pass changed.
sub('self.add(run, OsStr::new(own), None);', 'self.add(run, OsStr::new(own), spared.filter(|_| planted("spared-own-directories") || planted("spared-by-name")));')
sub('self.add(run, kill, None);', 'self.add(run, kill, spared.filter(|_| planted("spared-kill-directories") || planted("spared-by-name")));')
sub('reached.add_run(dir, name, None);', 'let around = own.filter(|own| parent.ancestors().any(|above| identity(above).ok() == Some(*own)));\n        reached.add_run(dir, name, around.filter(|_| planted("dir-spared")));')
sub('self.add(&directory, &name, spared);', 'self.add(&directory, &name, spared.filter(|_| !planted("never-spared")));')
sub('if (is_link || spared != Some(found)) &&', 'if !(planted("links-not-listed") && is_link) && ((is_link && !planted("spared-by-link")) || spared != Some(found)) &&')
sub('reached.noted(&manifest, manifest.symlink_metadata()).is_some()', '(reached.noted(&manifest, manifest.symlink_metadata()).is_some() || planted("manifest-ignored"))')
# The older ones, against the code as it is now.
sub('        if !is_absent(&e) {' if '        if !is_absent(&e) {\n                    self.unread' in t else '                if !is_absent(&e) {', '                if !is_absent(&e) && !planted("fails-open") {')
sub('            self.unread.get_or_insert(e);', '            if !planted("lookup-fails-open") {\n                self.unread.get_or_insert(e);\n            }')
sub('                self.names.insert((directory, name));', '                if !planted("ends-only") || end.as_ref().is_ok_and(|e| e.as_ref().is_some_and(|e| e.file_name() == Some(&name))) {\n                    self.names.insert((directory, name));\n                }')
sub('    if let Some(dir) = &dir {\n        let around', '    if planted("dir-way-ignored") {\n        reached.names.clear();\n    }\n    if let Some(dir) = &dir {\n        let around')
sub('        passed.insert(directory.to_path_buf());', '        if !planted("resolved-only") {\n            passed.insert(directory.to_path_buf());\n        }')
sub('    for run in passed {', '    if planted("resolved-only") {\n        passed.extend(parent.ancestors().map(Path::to_path_buf));\n    }\n    for run in passed {')
sub('        return Ok(true);\n    }\n    reached.unread', '        return Ok(true);\n    }\n    if planted("control") {\n        return Ok(true);\n    }\n    reached.unread')
sub('        pass(&at, &part);', '        if !(planted("up-ignored") && part == "..") {\n            pass(&at, &part);\n        }')
sub('    directory.metadata().map(|found| (found.dev(), found.ino()))', '''    if planted("by-path") {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        directory.hash(&mut hash);
        return directory.metadata().map(|_| (0, hash.finish()));
    }
    directory.metadata().map(|found| (found.dev(), found.ino()))''')
sub('if links == LINKS =>', 'if links == LINKS + u32::from(planted("links-41")) || (planted("links-8") && links == 8) =>')
sub('.chain([name])', '.chain([name].into_iter().filter(|_| !planted("kill-to-come")))')
# The two assertions on DIR's own names: a file of DIR that the search does not know, and a search made without --out too.
sub('for own in OWN_FILES.iter().chain(&OWN_DIRECTORIES) {', 'for own in OWN_FILES.iter().filter(|own| **own != files::IMAGE_A || !planted("own-file-missing")).chain(&OWN_DIRECTORIES) {')
sub('if to.is_some() && is_reached(', 'if (to.is_some() || planted("default-judged")) && is_reached(')
# The exception for DIR inside another run, also for a FILE outside DIR (the fourth inspection's plant).
sub('let spared = own.filter(|own| parent.ancestors()', 'let spared = own.filter(|own| planted("spared-always") || parent.ancestors()')
if '--check' not in sys.argv:
    open(f, 'w').write(t)
