//! Peak-RSS delta check (conformance-design §6.1, §6.3).
mod common;
use common::*;

// @spec NC-LIB-CONF-026
#[test]
fn the_probe_reports_the_peak_rss_of_its_child() {
    let o = run(&["rss-probe", "--", "python3", "-c", "b = bytearray(64 << 20); b[::4096] = b'x' * len(b[::4096])"]);
    let t = text(&o);
    assert!(o.status.success(), "{t}");
    let kib: u64 = t.split("maxrss_kib=").nth(1).and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).unwrap_or_else(|| panic!("{t}"));
    assert!(kib >= 64 * 1024, "{kib} KiB");
    assert!(kib < 1024 * 1024, "{kib} KiB");
}

// @spec NC-LIB-CONF-026
#[test]
fn the_rss_check_compares_two_run_lengths_per_runtime() {
    let out = scratch("rss-small");
    let o = run(&["rss", "--out", out.to_str().unwrap(), "--small", "10000", "--large", "100000"]);
    let t = text(&o);
    assert!(t.contains("nc-rust 10000 records peak_rss_kib="), "{t}");
    assert!(t.contains("nc-rust 100000 records peak_rss_kib="), "{t}");
    assert!(t.contains("nc-rust delta_kib="), "{t}");
    assert!(matches!(o.status.code(), Some(0) | Some(2)), "{t}");
}

// @spec NC-LIB-CONF-026
#[test]
#[ignore = "full scale: generates 1.4 GB of fixtures; run with --ignored"]
fn nc_rust_peak_rss_at_ten_million_records_is_within_4_mib_of_one_million() {
    let out = scratch("rss-full");
    let o = run(&["rss", "--out", out.to_str().unwrap()]);
    let t = text(&o);
    assert!(t.contains("nc-rust delta_kib=") && t.contains("nc-rust pass"), "{t}");
}
