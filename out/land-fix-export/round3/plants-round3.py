#!/usr/bin/env python3
"""Plants, behind NC_PLANT=<name>. I2, I4, I5 and I6 are those of INSPECT-2.md; the others are defects of the steps this round added
to the order. Usage: plants-round3.py <scratch tree>."""
import sys
R=sys.argv[1]+'/gym/card-year/src/'
def sub(f,a,b):
    t=open(R+f).read(); assert t.count(a)==1,(f,t.count(a),a); open(R+f,'w').write(t.replace(a,b))
P='super::epochs::planted'
sub('proof/epochs.rs','impl Epochs {','pub(crate) fn planted(name: &str) -> bool {\n    std::env::var("NC_PLANT").is_ok_and(|v| v == name)\n}\n\nimpl Epochs {')
# I2: an unreadable epochs.tsv is judged before the images; a and b: any 74, or only a failed read of a regular file.
sub('proof/image.rs','        if let Some(e) = foreign {\n            return Err(e);\n        }\n',f'''        if let Some(Err(e)) = &evidence {{
            let is_directory = dir.join(EPOCHS).is_dir();
            if e.exit == 74 && ({P}("I2a") || ({P}("I2b") && !is_directory)) {{
                return Err(ProofError {{ exit: e.exit, code: e.code, message: e.message.clone() }});
            }}
        }}
        if let Some(e) = foreign {{
            return Err(e);
        }}
''')
# I4: two refusals of a file that grew are not the same.
sub('proof/image.rs','let evidence = || Ok(Epochs::read(dir).and_then(',f'''let evidence = || Ok(Epochs::read(dir).map_err(|mut e| {{
                if {P}("I4") {{
                    e.message += &format!(" ({{}} bytes)", std::fs::metadata(dir.join(EPOCHS)).map_or(0, |found| found.len()));
                }}
                e
            }}).and_then(''')
# I5: the unfinished line is not compared.
sub('proof/image.rs','        if evidence()? == before {','        if same(&evidence()?, &before) {')
sub('proof/image.rs','pub fn between_two_readings<E: PartialEq, T>(',f'''pub fn between_two_readings<E: PartialEq + 'static, T>(''')
sub('proof/image.rs','/// How often [`between_two_readings`]',f'''type Reading = Result<(Epochs, bool), ProofError>;

fn same<E: PartialEq + 'static>(a: &E, b: &E) -> bool {{
    let of = |e: &E| (e as &dyn std::any::Any).downcast_ref::<Reading>().and_then(|e| e.as_ref().ok()).map(|(epochs, _)| epochs.clone());
    match (of(a), of(b)) {{
        (Some(a), Some(b)) if {P}("I5") => a == b,
        _ => a == b,
    }}
}}

/// How often [`between_two_readings`]''')
# I6: a character device is opened.
sub('proof/epochs.rs','if !kind::readable(&path)? {','use std::os::unix::fs::FileTypeExt;\n        let device = std::fs::metadata(&path).is_ok_and(|found| found.file_type().is_char_device());\n        if !(planted("I6") && device) && !kind::readable(&path)? {')
# With --epoch.
sub('proof/image.rs','        if let [(a, first), (b, second)] = &valid[..] {\n            if first.header.epoch_id == second.header.epoch_id {',f'''        if let [(a, first), (b, second)] = &valid[..] {{
            if first.header.epoch_id == second.header.epoch_id && !(wanted.epoch.is_some() && {P}("asked-before-twice")) {{''')
sub('proof/check_cmd.rs','    let Choice { damaged, chosen } = choose(',f'''    if epoch.is_some() && {P}("epochs-read-for-an-epoch") {{
        super::epochs::Epochs::read(dir)?;
    }}
    if {P}("previous-first") {{
        read_previous(previous, &manifest, out)?;
    }}
    if {P}("sinks-before-the-image") {{
        records_in(&dir.join(files::EGRESS))?;
        records_in(&dir.join(files::DLQ))?;
    }}
    let Choice {{ damaged, chosen }} = choose(''')
sub('proof/check_cmd.rs','    let previous = read_previous(previous, &manifest, out)?;\n\n',f'''    if {P}("sinks-before-previous") {{
        records_in(&dir.join(files::EGRESS))?;
        records_in(&dir.join(files::DLQ))?;
    }}
    if {P}("kept-before-previous") {{
        if let Some(epoch) = kept_epochs(dir)?.into_iter().rfind(|&e| e < checked.header.epoch_id) {{
            if let Some(Ok(image)) = Image::read(&rundir::image_path(dir, epoch))? {{
                check_belongs(&image, &manifest)?;
            }}
        }}
    }}
    let previous = read_previous(previous, &manifest, out)?;
    if {P}("not-earlier-before-sinks") && previous.as_ref().is_some_and(|p| p.header.epoch_id >= checked.header.epoch_id) {{
        return Err(ProofError::usage("--previous holds epoch 8, which is not before"));
    }}

''')
sub('proof/check_cmd.rs','            Err(e) if e.exit == 65 => unreadable',f'            Err(e) if e.exit == 65 && !(e.message.contains("slot count") && {P}("kept-slot-count-refused")) => unreadable')
sub('proof/check_cmd.rs','    if let Some(epoch) = kept_epochs(dir)?.into_iter().rfind(|&e| e < checked.header.epoch_id) {\n        let path',f'''    let sound = |e: u64| !{P}("older-kept-instead") || matches!(Image::read_for(&rundir::image_path(dir, e), Some(&manifest)), Ok(Some(Ok(image))) if image.header.epoch_id == e);
    if let Some(epoch) = kept_epochs(dir)?.into_iter().rfind(|&e| e < checked.header.epoch_id && sound(e)) {{
        let path''')
sub('proof/report_cmd.rs','            let Choice { damaged, chosen } = choose(dir, &wanted)?;',f'''            if {P}("report-passes-foreign") {{
                let _ = choose(dir, &Wanted {{ manifest: None, ..wanted }})?.chosen?;
            }}
            let Choice {{ damaged, chosen }} = choose(dir, &wanted)?;''')
