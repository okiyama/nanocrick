#!/usr/bin/env python3
"""Plants defects behind NC_PLANT=<name> in a worktree of cc/m-fix-export. Usage: plants.py <worktree>. Undo: git checkout -- gym/card-year/src"""
import sys
root = sys.argv[1] + '/gym/card-year/src/proof/'
def sub(f, old, new, count=1):
    t = open(root + f).read()
    assert t.count(old) == count, (f, old, t.count(old))
    open(root + f, 'w').write(t.replace(old, new))
P = 'super::common::planted'
sub('common.rs', 'pub(crate) fn decimal<', '/// A planted defect.\npub(crate) fn planted(name: &str) -> bool {\n    std::env::var("NC_PLANT").is_ok_and(|p| p == name)\n}\n\npub(crate) fn decimal<')
# B1: the line against its header
sub('epochs.rs', '(line == of_header).then(', f'''(line == of_header || {P}("line-unchecked")
                || {P}("line-id-only") && line.epoch_id == of_header.epoch_id
                || {P}("line-no-root") && EpochLine {{ state_root: of_header.state_root, ..line.clone() }} == of_header).then(''')
sub('epochs.rs', 'None => return Err(refuse(format!("line {number}', f'None if {P}("line-skipped") => {{}}\n                None => return Err(refuse(format!("line {{number}}')
# image.rs
sub('image.rs', 'if evidence()? == before {', f'if {P}("read-once") || evidence()? == before {{')
sub('image.rs', 'FileState::Foreign(e) => pair.foreign = ', f'FileState::Foreign(_) if {P}("foreign-ignored") => {{}}\n            FileState::Foreign(e) => pair.foreign = ')
sub('image.rs', 'for (_, whole) in &valid {', f'''let newest = valid.iter().map(|(_, whole)| whole.header.epoch_id).max();
            for (_, whole) in valid.iter().filter(|(_, whole)| !{P}("foreign-older-ignored") || Some(whole.header.epoch_id) == newest) {{''')
sub('image.rs', 'line.epoch_id == epoch && line.header != own)', f'line.epoch_id == epoch && if {P}("root-only") {{ line.state_root != header.state_root }} else {{ line.header != own }})')
sub('image.rs', 'end.starts_with(b"e")', f'end.starts_with(if {P}("whole-word") {{ &b"epoch"[..] }} else {{ &b"e"[..] }})')
sub('image.rs', 'format!("{}: {why}{named}", path.display())))?;', f'format!("{{}}: {{why}}{{}}", path.display(), if {P}("damaged-unnamed") {{ "" }} else {{ named.as_str() }})))?;')
# export_cmd.rs
sub('export_cmd.rs', '    for path in [file, given] {\n', f'''    if {P}("dir-alone") {{
        if let Some(below) = dir.as_ref().and_then(|dir| file.strip_prefix(dir).ok()) {{
            return is_own(below) || is_linked_from(dir.as_ref().unwrap(), file);
        }}
    }}
    for path in [file, given] {{
        if {P}("resolved-only") && path != file {{
            continue;
        }}
''')
sub('export_cmd.rs', '            if is_dir {\n                break;', f'            if is_dir && !{P}("above-dir-too") || {P}("nearest-only") {{\n                break;')
sub('export_cmd.rs', '(!is_dir && below == Path::new(rundir::EXPORT))', f'(!is_dir && !{P}("others-export") && below == Path::new(rundir::EXPORT))')
sub('export_cmd.rs', '    dir.is_some_and(|dir| is_linked_from(&dir, file))', f'    dir.is_some_and(|dir| !{P}("dir-links-only-on-path") && is_linked_from(&dir, file))')
sub('export_cmd.rs', '    let kills = std::fs', f'    if {P}("links-ignored") {{\n        return false;\n    }}\n    let kills = std::fs')
sub('export_cmd.rs', 'chain(kills).map(', f'chain(kills.filter(|_| !{P}("kill-links-ignored"))).map(')
sub('export_cmd.rs', 'found.is_dir() && is_linked_from_inside(&at, file)', f'!{P}("inner-links-ignored") && found.is_dir() && is_linked_from_inside(&at, file)')
sub('export_cmd.rs', 'kind.is_dir() && is_linked_from_inside(&entry.path(), file)', f'!{P}("one-level") && kind.is_dir() && is_linked_from_inside(&entry.path(), file)')
sub('export_cmd.rs', '    for _ in 0..LINKS {', f'    for _ in 0..if {P}("one-hop") {{ 1 }} else {{ LINKS }} {{')
sub('export_cmd.rs', '    let digits = |text', f'    if {P}("any-kill-name") {{\n        return name.starts_with("kill-");\n    }}\n    let digits = |text')
sub('export_cmd.rs', 'Some(("at", plans)) => hex(plans)', f'Some(("at", plans)) => !{P}("no-kill-at") && hex(plans)')
sub('export_cmd.rs', 'Ok(kind) if kind.is_symlink() => leads_to(entry.path(), file),', f'Ok(kind) if kind.is_symlink() => leads_to(entry.path(), file) || {P}("links-walked") && is_linked_from_inside(&entry.path(), file),')
sub('export_cmd.rs', 'if to.is_some() && belongs', f'if (to.is_some() || {P}("default-judged")) && belongs')
# the control: an image later than every line is accepted
sub('image.rs', 'if epoch > last {', f'if epoch > last && !{P}("control") {{')
