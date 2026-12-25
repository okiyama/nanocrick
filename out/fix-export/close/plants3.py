#!/usr/bin/env python3
"""Plants defects of the search in export_cmd.rs behind NC_PLANT=<name>. Usage: plants3.py <worktree>. Undo: git checkout -- gym/card-year/src"""
import sys
f=sys.argv[1]+'/gym/card-year/src/proof/export_cmd.rs'; t=open(f).read()
def sub(a,b):
    global t
    assert t.count(a)==1,(a,t.count(a)); t=t.replace(a,b)
P='planted'
sub('/// The longest chain of links','fn planted(name: &str) -> bool {\n    std::env::var("NC_PLANT").is_ok_and(|p| p == name)\n}\n\n/// The longest chain of links')
sub('if !(is_contained && self.spared == Some(found))',f'if !({P}("links-not-listed") && !is_contained) && !((is_contained || {P}("spared-by-link")) && self.spared == Some(found) && !{P}("never-spared"))')
sub('if !is_absent(&e) {',f'if !is_absent(&e) && !{P}("fails-open") {{')
sub('            self.unread.get_or_insert(e);',f'            if !{P}("lookup-fails-open") {{\n                self.unread.get_or_insert(e);\n            }}')
sub('                self.names.insert((directory, name));',f'                if !{P}("ends-only") || end.as_ref().is_ok_and(|e| e.as_ref().is_some_and(|e| e.file_name() == Some(&name))) {{\n                    self.names.insert((directory, name));\n                }}')
sub('    if let Some(dir) = &dir {\n        reached.add_run(dir, name);',f'    if {P}("dir-way-ignored") {{\n        reached.names.clear();\n    }}\n    if let Some(dir) = &dir {{\n        reached.add_run(dir, name);')
sub('        passed.insert(directory.to_path_buf());',f'        if !{P}("resolved-only") {{\n            passed.insert(directory.to_path_buf());\n        }}')
sub('    for run in passed {',f'    if {P}("resolved-only") {{\n        passed.extend(parent.ancestors().map(Path::to_path_buf));\n    }}\n    for run in passed {{')
sub('        return Ok(true);\n    }\n    reached.unread',f'        return Ok(true);\n    }}\n    if {P}("control") {{\n        return Ok(true);\n    }}\n    reached.unread')
open(f,'w').write(t)
