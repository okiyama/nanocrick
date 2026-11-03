//! `nc-conformance matrix|crash|syscall-order|rss|rss-probe` (conformance-design §6.3).
use nc_conformance::{cell, crash, matrix, rss, strace};
use std::path::PathBuf;

const USAGE: &str = "usage: nc-conformance matrix [--out DIR] [--golden DIR] [--nc-rust BIN] [--fixture G] [--runtime R] [--partition P] [--batch B] [--ring R] [--verify on|off]...
       nc-conformance crash [--out DIR] [--nc-rust BIN] [--nc-rust-fault BIN] [--runtime nc-rust|nc-go|nc-elixir]... [--random-iterations N]
       nc-conformance syscall-order [--out DIR] [--nc-rust BIN]
       nc-conformance rss [--out DIR] [--nc-rust BIN] [--small N] [--large N] [--limit-kib K] [--runs N]
       nc-conformance rss-probe -- CMD [ARGS]...
Every runtime invocation is limited to NC_CONFORMANCE_TIMEOUT_S seconds (default 900).";

fn die(m: &str) -> ! {
    eprintln!("{m}\n{USAGE}");
    std::process::exit(64)
}

/// Flag/value pairs after the subcommand.
fn pairs(args: &[String]) -> Vec<(String, String)> {
    args.chunks(2)
        .map(|c| match c {
            [f, v] if f.starts_with("--") => (f.clone(), v.clone()),
            _ => die(&format!("expected --flag VALUE pairs, got {c:?}")),
        })
        .collect()
}

fn num<T: std::str::FromStr>(f: &str, v: &str) -> T {
    v.parse().unwrap_or_else(|_| die(&format!("{f} expects a number, got {v}")))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut print = |l: &str| println!("{l}");
    let Some(cmd) = args.first() else { die("missing subcommand") };
    let rest = &args[1..];
    if cmd != "rss-probe" {
        if let Err(e) = cell::time_limit() {
            die(&e);
        }
    }
    let code = match cmd.as_str() {
        "rss-probe" => {
            let cmdline = match rest.split_first() {
                Some((dd, c)) if dd == "--" && !c.is_empty() => c,
                _ => die("rss-probe expects -- CMD [ARGS]..."),
            };
            match rss::probe(cmdline) {
                Ok((st, kib)) => {
                    println!("maxrss_kib={kib} exit={}", st.code().map_or_else(|| format!("signal:{st}"), |c| c.to_string()));
                    0
                }
                Err(e) => {
                    eprintln!("{e}");
                    1
                }
            }
        }
        "matrix" => {
            let mut o = matrix::Options { out: cell::default_out("matrix"), golden: matrix::committed_golden(), nc_rust: None, filter: Default::default() };
            for (f, v) in pairs(rest) {
                match f.as_str() {
                    "--out" => o.out = v.into(),
                    "--golden" => o.golden = v.into(),
                    "--nc-rust" => o.nc_rust = Some(v.into()),
                    "--fixture" => o.filter.fixtures.push(v),
                    "--runtime" => o.filter.runtimes.push(v),
                    "--partition" => o.filter.partitions.push(v),
                    "--batch" => o.filter.batches.push(num(&f, &v)),
                    "--ring" => o.filter.rings.push(num(&f, &v)),
                    "--verify" => o.filter.verify.push(match v.as_str() {
                        "on" => true,
                        "off" => false,
                        _ => die("--verify expects on or off"),
                    }),
                    _ => die(&format!("unknown flag {f}")),
                }
            }
            if let Err(e) = o.filter.validate() {
                die(&e);
            }
            matrix::run(&o, &mut print)
        }
        "crash" => {
            let mut o = crash::Options { out: cell::default_out("crash"), nc_rust: None, nc_rust_fault: None, runtimes: Vec::new(), random_iterations: 50 };
            for (f, v) in pairs(rest) {
                match f.as_str() {
                    "--out" => o.out = v.into(),
                    "--nc-rust" => o.nc_rust = Some(v.into()),
                    "--nc-rust-fault" => o.nc_rust_fault = Some(v.into()),
                    "--runtime" => {
                        if !crash::RUNTIMES.iter().any(|(label, _)| *label == v) {
                            let names: Vec<&str> = crash::RUNTIMES.iter().map(|(label, _)| *label).collect();
                            die(&format!("--runtime expects one of {}, got {v}", names.join(", ")));
                        }
                        o.runtimes.push(v);
                    }
                    "--random-iterations" => o.random_iterations = num(&f, &v),
                    _ => die(&format!("unknown flag {f}")),
                }
            }
            crash::run(&o, &mut print)
        }
        "syscall-order" => {
            let mut o = strace::Options { out: cell::default_out("syscall-order"), nc_rust: None };
            for (f, v) in pairs(rest) {
                match f.as_str() {
                    "--out" => o.out = v.into(),
                    "--nc-rust" => o.nc_rust = Some(PathBuf::from(v)),
                    _ => die(&format!("unknown flag {f}")),
                }
            }
            strace::run(&o, &mut print)
        }
        "rss" => {
            let mut o = rss::Options { out: cell::default_out("rss"), nc_rust: None, small: 1_000_000, large: 10_000_000, limit_kib: 4096, runs: 3 };
            for (f, v) in pairs(rest) {
                match f.as_str() {
                    "--out" => o.out = v.into(),
                    "--nc-rust" => o.nc_rust = Some(v.into()),
                    "--small" => o.small = num(&f, &v),
                    "--large" => o.large = num(&f, &v),
                    "--limit-kib" => o.limit_kib = num(&f, &v),
                    "--runs" => {
                        o.runs = num(&f, &v);
                        if o.runs == 0 {
                            die("--runs expects at least 1");
                        }
                    }
                    _ => die(&format!("unknown flag {f}")),
                }
            }
            rss::run(&o, &mut print)
        }
        other => die(&format!("unknown subcommand {other}")),
    };
    std::process::exit(code);
}
