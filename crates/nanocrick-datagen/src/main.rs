//! `nc-datagen emit g1|g2|g3|a1 --out FILE`: writes a golden fixture's ingress stream (conformance-design §5),
//! the same bytes the conformance matrix feeds every runtime. Exit 0 on success, 64 on a usage error,
//! 74 when the file cannot be written.
use std::path::Path;

const USAGE: &str = "usage: nc-datagen emit g1|g2|g3|a1 --out FILE";

fn die(code: i32, message: &str) -> ! {
    eprintln!("nc-datagen: {message}\n{USAGE}");
    std::process::exit(code)
}

// @spec NC-DST-CONF-020, NC-DST-CONF-033
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (fixture, out) = match args.as_slice() {
        [cmd, fixture, flag, out] if cmd == "emit" && flag == "--out" => (fixture.as_str(), out.as_str()),
        _ => die(64, "expected: emit g1|g2|g3|a1 --out FILE"),
    };
    let records = match fixture {
        "g1" => nc_datagen::g1(),
        "g2" => nc_datagen::g2(),
        "g3" => nc_datagen::g3(),
        "a1" => nc_datagen::a1(),
        other => die(64, &format!("unknown fixture {other}")),
    };
    if let Err(e) = nc_datagen::write_file(Path::new(out), &records) {
        eprintln!("nc-datagen: {out}: {e}");
        std::process::exit(74);
    }
}
