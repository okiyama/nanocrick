#!/usr/bin/env python3
"""Plants, behind NC_PLANT=<name>, defects of the order in which export, check and report refuse. Usage: plants-close.py <scratch tree>."""
import sys
R=sys.argv[1]+'/gym/card-year/src/'
def sub(f,a,b):
    t=open(R+f).read(); assert t.count(a)==1,(f,t.count(a),a); open(R+f,'w').write(t.replace(a,b))
P='super::epochs::planted'
sub('proof/epochs.rs','impl Epochs {','pub(crate) fn planted(name: &str) -> bool {\n    std::env::var("NC_PLANT").is_ok_and(|v| v == name)\n}\n\nimpl Epochs {')
def before(name, also=''):
    return f'''        if {P}("{name}"){also} {{
            if let Some(Err(e)) = &evidence {{
                return Err(ProofError {{ exit: e.exit, code: e.code, message: e.message.clone() }});
            }}
        }}
'''
# The inspector's plant: with a manifest, epochs.tsv is judged before the images; and the same for export, and one step further down each time.
sub('proof/image.rs','        if let Some(e) = foreign {\n            return Err(e);\n        }\n',
  before('evidence-first-with-manifest',' && wanted.manifest.is_some()')+before('evidence-first-without',' && wanted.manifest.is_none()')
  +f'        let foreign = if {P}("header-of-another-run-passed-over") {{ None }} else {{ foreign }};\n        if let Some(e) = foreign {{\n            return Err(e);\n        }}\n')
sub('proof/image.rs','        if let [(a, first), (b, second)] = &valid[..] {\n',before('evidence-before-twice')
  +'        if let [(a, first), (b, second)] = &valid[..] {\n')
sub('proof/image.rs','        if let Some(manifest) = wanted.manifest {\n            let constants',
  f'''        if {P}("twice-before-foreign") {{
            if let [(_, first), (_, second)] = &valid[..] {{
                if first.header.epoch_id == second.header.epoch_id {{
                    return refuse("NC-E-INVARIANT", "both hold one epoch".into());
                }}
            }}
        }}
        if let Some(manifest) = wanted.manifest {{
            let constants''')
sub('proof/image.rs','        let Some((path, whole)) = valid.into_iter().max',before('evidence-before-none-valid')+'        let Some((path, whole)) = valid.into_iter().max')
sub('proof/image.rs','            (Some(evidence), pair)',f'            if {P}("kind-before-the-images") {{\n                crate::run::kind::readable(&dir.join(EPOCHS))?;\n            }}\n            (Some(evidence), pair)')
sub('proof/image.rs','        let (epochs, unfinished) = evidence.unwrap_or_else(|| Ok(Default::default()))?;',
  f'''        if {P}("not-last-before-evidence") && valid_count == 1 && damaged.is_empty() && !wanted.older {{
            return Err(ProofError::refusal(code::NOT_LAST, String::from("older")));
        }}
        let (epochs, unfinished) = match evidence.unwrap_or_else(|| Ok(Default::default())) {{
            Err(_) if {P}("evidence-ignored-for-an-older-image") && wanted.older && valid_count == 1 && damaged.is_empty() => Default::default(),
            other => other?,
        }};''')
sub('proof/image.rs','    let refuse = |code, why: String| Err(NcError::new(code, why).into());\n    let chosen','    let valid_count = valid.len();\n    let refuse = |code, why: String| Err(NcError::new(code, why).into());\n    let chosen')
sub('proof/epochs.rs','if !kind::readable(&path)? {','if !planted("kind-not-judged") && !kind::readable(&path)? {')
sub('proof/epochs.rs','        // Looked at before','        if planted("links-refused") {\n            kind::plain(&path)?;\n        }\n        // Looked at before')
sub('proof/epochs.rs','        let mut read = Epochs::default();\n','        let mut read = Epochs::default();\n        let changed = || ProofError::from(refusal(CHANGED, format!("{}: changed; `card-year run --fresh`", path.display())));\n        if planted("changed-wins") && complete.lines().any(|l| l == "changed") {\n            return Err(changed());\n        }\n        if planted("malformed-wins") && complete.lines().skip(1).any(|l| parse_line(l).is_none()) {\n            return Err(refuse("malformed".into()));\n        }\n')
sub('proof/check_cmd.rs','    let Choice { damaged, chosen } = choose(',f'    if {P}("sinks-first") {{\n        records_in(&dir.join(files::EGRESS))?;\n        records_in(&dir.join(files::DLQ))?;\n    }}\n    let Choice {{ damaged, chosen }} = choose(')
# The first two steps of the order.
sub('proof/image.rs','let (evidence, pair) = between_two_readings(evidence, || read_pair(dir, wanted.manifest))?;',
 f'let (evidence, pair) = match between_two_readings(evidence, || read_pair(dir, wanted.manifest)) {{\n                Err(e) if e.exit == 75 && {P}("locked-after-the-images") => (Err(e), read_pair(dir, wanted.manifest)?),\n                other => other?,\n            }};')
sub('proof/image.rs','        match read_file(&path, manifest)? {\n            FileState::Absent => {}',
 f'        let found = match read_file(&path, manifest) {{\n            Err(e) if {P}("unreadable-is-no-valid-image") => Ok(FileState::Invalid(e.message)),\n            other => other,\n        }};\n        match found? {{\n            FileState::Absent => {{}}')
