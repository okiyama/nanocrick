//! `nc-layout [--out DIR] [--fields FILE] [--listing NAME=FILE]...` (conformance-design §2.1).
use nc_layout::{drive, Paths};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut out, mut fields, mut extra) = (None, None, Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next().cloned().unwrap_or_else(|| {
                eprintln!("{a} needs a value");
                std::process::exit(64)
            })
        };
        match a.as_str() {
            "--out" => out = Some(PathBuf::from(val())),
            "--fields" => fields = Some(PathBuf::from(val())),
            "--listing" => {
                let v = val();
                let Some((n, f)) = v.split_once('=') else {
                    eprintln!("--listing expects NAME=FILE");
                    std::process::exit(64)
                };
                extra.push((n.to_string(), PathBuf::from(f)));
            }
            _ => {
                eprintln!("usage: nc-layout [--out DIR] [--fields FILE] [--listing NAME=FILE]...");
                std::process::exit(64)
            }
        }
    }
    let mut p = Paths::from_crate(out);
    if let Some(f) = fields {
        p.fields = f;
    }
    let r = drive(&p, &extra);
    for l in &r.lines {
        println!("{l}");
    }
    std::process::exit(r.exit);
}
