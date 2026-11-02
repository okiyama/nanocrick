//! `fraud-bench [--out DIR] [--records N] [--slots N] [--barrier N] [--runs N] [--dist uniform|zipf]...
//! [--nc-rust BIN] [--results FILE] [--host TEXT]` (fraud-velocity-design §1.1).
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let o = nc_gym_fraud::parse_args(&args).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(64)
    });
    let code = nc_gym_fraud::run(&o, &mut |l| println!("{l}"));
    std::process::exit(code);
}
