//! `fraud-bench [--out DIR] [--records N] [--slots N] [--barrier N] [--runs N] [--dist uniform|zipf]...
//! [--nc-rust BIN] [--results FILE] [--host TEXT] [--lock FILE] [--max-load L] [--phases] [--hotpath]
//! [--skip-matrix] [--upgrade [--upgrade-epoch E]]` (fraud-velocity-design §1.1–§1.3).
//!
//! `fraud-bench __upgrade-leg ...` is the internal leg child of the upgrade benchmark (§1.3).
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some(nc_gym_fraud::upgrade::LEG) {
        std::process::exit(nc_gym_fraud::upgrade::leg_main(&args[1..]));
    }
    let o = nc_gym_fraud::parse_args(&args).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(64)
    });
    let code = nc_gym_fraud::run(&o, &mut |l| println!("{l}"));
    std::process::exit(code);
}
