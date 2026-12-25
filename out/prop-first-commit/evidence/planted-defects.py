p='/home/claude/nc/wt/prop-first-commit/crates/nanocrick-core/src/savepoint.rs'
s=open(p).read()
def r(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
r("const PAGE: u64 = 4096;\n","const PAGE: u64 = 4096;\n#[cfg(feature=\"fs\")]\nfn mu(k: &str) -> bool { std::env::var(\"NC_MUT\").is_ok_and(|v| v == k) }\n")
r("let cached = self.leaves[target.idx()].take();","let cached = if mu(\"keepcache\") { self.leaves[target.idx()].clone() } else { self.leaves[target.idx()].take() };")
r("            _ => self.commit_create(state, h, target, &path),\n","""            _ if exists && mu("inplace") => { self.acc[target.idx()].set_all(); self.commit_in_place(state, h, target, &path, vec![[0u8; 32]; chunk_count(self.slot_count) as usize]) }
            _ => self.commit_create(state, h, target, &path),
""")
r("        .map_err(|e| NcError::io(path.display(), e))?;\n        self.acc","        .map_err(|e| { if mu(\"advance\") { self.latest = Some(target); } NcError::io(path.display(), e) })?;\n        self.acc")
r("        st.sync_data(&mut f)?;\n        fault(\"tmp_synced\"","        if !mu(\"notmpsync\") { st.sync_data(&mut f)?; }\n        fault(\"tmp_synced\"")
r("        st.rename(&tmp, path)?;\n","        if mu(\"removefirst\") && st.exists(path)? { st.remove(path)?; }\n        st.rename(&tmp, path)?;\n")
r("        st.sync_dir(path.parent().unwrap_or(Path::new(\"\")))?;\n        span.stop();","        if !mu(\"nodirsync\") { st.sync_dir(path.parent().unwrap_or(Path::new(\"\")))?; }\n        span.stop();")
r("        let live = state.as_bytes();\n        let slots = &live[..(slot_count * 64) as usize];\n        // One write per","        if leaves[0] == [0u8; 32] && mu(\"inplace\") { st.set_len(&mut f, 0)?; st.set_len(&mut f, file_size(slot_count))?; }\n        let live = state.as_bytes();\n        let slots = &live[..(slot_count * 64) as usize];\n        // One write per")
r("phases::time(Phase::CommitSync, || st.sync_data(&mut f))?;\n        phases::time(Phase::CommitWrite, || st.write_at(&mut f, 0,","if !mu(\"nosync1\") { phases::time(Phase::CommitSync, || st.sync_data(&mut f))?; }\n        phases::time(Phase::CommitWrite, || st.write_at(&mut f, 0,")
r("phases::time(Phase::CommitSync, || st.sync_data(&mut f))?;\n        fault(\"synced\"","if !mu(\"nosync2\") { phases::time(Phase::CommitSync, || st.sync_data(&mut f))?; }\n        fault(\"synced\"")
open(p,'w').write(s)
