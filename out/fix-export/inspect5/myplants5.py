"""Two plants of my own on top of plants6.py. Usage: myplants5.py <worktree>"""
import sys
f = sys.argv[1] + '/gym/card-year/src/proof/export_cmd.rs'; t = open(f).read()
def sub(a, b):
    global t
    assert t.count(a) == 1, a
    t = t.replace(a, b)
# the exception holds as soon as DIR lies below a passed directory, wherever FILE is
sub('own.filter(|own| planted("spared-always") ||', 'own.filter(|own| planted("spared-always") || (planted("spared-below-passed") && dir.as_ref().is_some_and(|d| d.ancestors().skip(1).any(|a| a != Path::new("/") && passed.contains(a)))) ||')
# a link found inside DIR is not followed for the run around it
sub('        let Some(end) = self.add_way(directory, Path::new(name)) else { return };', '        if planted("dir-links-dropped") && spared.is_none() && directory.ancestors().skip(1).any(|a| is_kill_directory(&a.file_name().unwrap_or_default().to_string_lossy())) {\n            return;\n        }\n        let Some(end) = self.add_way(directory, Path::new(name)) else { return };')
open(f, 'w').write(t)
