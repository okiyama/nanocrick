fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(nc_zoo::run::main_with_args(&args));
}
