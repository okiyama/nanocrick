//! `nc-ingest`: transcode JSONL / Parquet to an ingress `.bin`, and emit claimed alerts.
fn main() {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    std::process::exit(nc_ingress::cli::main_with_os_args(&args));
}
