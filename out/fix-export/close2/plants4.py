#!/usr/bin/env python3
"""Runs close/plants3.py and plants more defects behind NC_PLANT=<name>. Usage: plants4.py <worktree>. Undo: git checkout -- gym/card-year/src"""
import subprocess, sys, os
here=os.path.dirname(os.path.abspath(__file__))
subprocess.run([sys.executable, here+'/../close/plants3.py', sys.argv[1]], check=True)
f=sys.argv[1]+'/gym/card-year/src/proof/export_cmd.rs'; t=open(f).read()
def sub(a,b):
    global t
    assert t.count(a)==1,(a,t.count(a)); t=t.replace(a,b)
sub('        pass(&at, &part);','        if !(planted("up-ignored") && part == "..") {\n            pass(&at, &part);\n        }')
sub('    directory.metadata().map(|found| (found.dev(), found.ino()))','''    if planted("by-path") {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        directory.hash(&mut hash);
        return directory.metadata().map(|_| (0, hash.finish()));
    }
    directory.metadata().map(|found| (found.dev(), found.ino()))''')
sub('if links == LINKS =>','if links == LINKS + u32::from(planted("links-41")) || (planted("links-8") && links == 8) =>')
sub('.chain([name])','.chain([name].into_iter().filter(|_| !planted("kill-to-come")))')
open(f,'w').write(t)
