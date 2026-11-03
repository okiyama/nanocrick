//! NC-MUSEUM-HS-030..034: the stop-line checks and the `records_in` resume check of every relay leg.
mod common;
use common::*;

/// Runs the healthy scenario with the stop line of `leg` (fixture g1) edited, expecting exit 1 at that leg.
fn expect_stop_line_failure(name: &str, leg: &str, edit: impl Fn(&str) -> String, needle: &str) {
    let env = Env::new(name);
    let line = String::from_utf8(env.get("g1", leg, "stderr")).unwrap();
    env.set_stop_line("g1", leg, edit(&line).trim_end());
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has(&format!("FAIL fixture=G1 run={leg}: {needle}"));
    assert_eq!(env.runs().last().unwrap().dir, leg, "no leg starts after the failing stop-line check\n{}", o.all());
    assert_ne!(env.calls().last().unwrap().kind, "export", "a leg whose stop line fails is not exported\n{}", o.all());
}

// @spec NC-MUSEUM-HS-030
#[test]
fn a_leg_whose_stop_line_code_is_not_nc_ok_fails_the_stop_line_check_even_with_exit_0() {
    for leg in ["leg1", "leg2", "leg3"] {
        expect_stop_line_failure(&format!("hs030-{leg}"), leg, |l| l.replace("\"code\":\"NC-OK\"", "\"code\":\"NC-E-IO\""), "stop line code is \"NC-E-IO\", expected \"NC-OK\"");
    }
}

// @spec NC-MUSEUM-HS-030
#[test]
fn a_leg_without_a_json_stop_line_on_stderr_fails_the_stop_line_check() {
    expect_stop_line_failure("hs030-none", "leg2", |_| "nc-go: finished\n".to_string(), "no JSON stop line on stderr");
    expect_stop_line_failure("hs030-empty", "leg1", |_| String::new(), "no JSON stop line on stderr");
}

// @spec NC-MUSEUM-HS-030
#[test]
fn the_stop_line_is_the_last_line_of_stderr_that_is_a_json_object() {
    // Noise before and after the stop line does not hide it.
    let env = Env::new("hs030-noise");
    for leg in ["leg1", "leg2", "leg3"] {
        let line = String::from_utf8(env.get("g1", leg, "stderr")).unwrap();
        env.put("g1", leg, "stderr", format!("warning: something happened\n{line}shutting down\n"));
    }
    env.run().assert_code(0);
    // An earlier OK line does not rescue a last JSON line that reports an error.
    expect_stop_line_failure(
        "hs030-last",
        "leg1",
        |l| format!("{l}{}", l.replace("\"code\":\"NC-OK\"", "\"code\":\"NC-E-INVARIANT\"")),
        "stop line code is \"NC-E-INVARIANT\", expected \"NC-OK\"",
    );
}

// @spec NC-MUSEUM-HS-030
#[test]
fn the_stop_line_is_the_last_json_object_line_with_a_code_key_after_trailing_whitespace_is_removed() {
    // An Erlang term after the stop line begins with `{` and ends with `}` but is not the stop line.
    let env = Env::new("hs030-tuple");
    for dir in ["ref-e1", "ref-e2", "ref-full", "leg1", "leg2", "leg3"] {
        let line = String::from_utf8(env.get("g1", dir, "stderr")).unwrap();
        env.put("g1", dir, "stderr", format!("{line}{{:ok, #PID<0.95.0>}}\n"));
    }
    env.run().assert_code(0);
    // A JSON object without a `code` key after the stop line is not the stop line either.
    let env = Env::new("hs030-nocode");
    for dir in ["leg1", "leg2", "leg3"] {
        let line = String::from_utf8(env.get("g1", dir, "stderr")).unwrap();
        env.put("g1", dir, "stderr", format!("{line}{{\"level\":\"warning\",\"msg\":\"slow disk\"}}\n"));
    }
    env.run().assert_code(0);
    // Trailing spaces, a tab or a carriage return after the closing brace do not hide the stop line.
    for (name, tail) in [("spaces", "   "), ("tab", " \t"), ("crlf", "\r")] {
        let env = Env::new(&format!("hs030-trailing-{name}"));
        for dir in ["ref-e1", "ref-e2", "ref-full", "leg1", "leg2", "leg3"] {
            let line = String::from_utf8(env.get("g1", dir, "stderr")).unwrap();
            env.put("g1", dir, "stderr", format!("{}{tail}\n", line.trim_end()));
        }
        let o = env.run();
        assert_eq!(o.code, 0, "{name}\n{}", o.all());
    }
}

// @spec NC-MUSEUM-HS-031
#[test]
fn leg_1_must_report_stop_at_epoch_and_last_epoch_1() {
    expect_stop_line_failure("hs031-stop", "leg1", |l| l.replace("\"stop\":\"stop_at_epoch\"", "\"stop\":\"end_of_input\""), "stop line stop is \"end_of_input\", expected \"stop_at_epoch\"");
    expect_stop_line_failure("hs031-epoch", "leg1", |l| l.replace("\"last_epoch\":1", "\"last_epoch\":2"), "stop line last_epoch is 2, expected 1");
}

// @spec NC-MUSEUM-HS-032
#[test]
fn leg_2_must_report_stop_at_epoch_and_last_epoch_2() {
    expect_stop_line_failure("hs032-stop", "leg2", |l| l.replace("\"stop\":\"stop_at_epoch\"", "\"stop\":\"end_of_stream\""), "stop line stop is \"end_of_stream\", expected \"stop_at_epoch\"");
    expect_stop_line_failure("hs032-epoch", "leg2", |l| l.replace("\"last_epoch\":2", "\"last_epoch\":1"), "stop line last_epoch is 1, expected 2");
}

// @spec NC-MUSEUM-HS-033
#[test]
fn leg_3_must_report_end_of_stream_and_last_epoch_4() {
    expect_stop_line_failure("hs033-stop", "leg3", |l| l.replace("\"stop\":\"end_of_stream\"", "\"stop\":\"end_of_input\""), "stop line stop is \"end_of_input\", expected \"end_of_stream\"");
    expect_stop_line_failure("hs033-epoch", "leg3", |l| l.replace("\"last_epoch\":4", "\"last_epoch\":3"), "stop line last_epoch is 3, expected 4");
}

// @spec NC-MUSEUM-HS-034
#[test]
fn records_in_must_equal_the_stop_cursor_minus_the_restore_cursor() {
    expect_stop_line_failure(
        "hs034-leg1",
        "leg1",
        |l| l.replace("\"records_in\":2500", "\"records_in\":2499"),
        "stop line records_in is 2499, expected 2500 (stop cursor 2500 - restore cursor 0)",
    );
    // A leg 2 that restarted from record 0 reports the whole stop cursor instead of the distance from the restore cursor.
    expect_stop_line_failure(
        "hs034-leg2",
        "leg2",
        |l| l.replace("\"records_in\":2500", "\"records_in\":5000"),
        "stop line records_in is 5000, expected 2500 (stop cursor 5000 - restore cursor 2500)",
    );
    // Leg 3 consumes END_OF_STREAM too: 10,001 - 5,000.
    expect_stop_line_failure(
        "hs034-leg3",
        "leg3",
        |l| l.replace("\"records_in\":5001", "\"records_in\":5000"),
        "stop line records_in is 5000, expected 5001 (stop cursor 10001 - restore cursor 5000)",
    );
}

// @spec NC-MUSEUM-HS-034
#[test]
fn the_cursors_are_read_from_the_export_headers_not_assumed() {
    let env = Env::new("hs034-headers");
    // The epoch-1 reference and leg 1 commit ingress_record_offset 2000 instead of 2500.
    for dir in ["ref-e1", "leg1"] {
        let mut export = env.get("g1", dir, "export");
        export[40..48].copy_from_slice(&2000u64.to_le_bytes());
        env.put("g1", dir, "export", export);
    }
    env.set_stop_line("g1", "leg1", stop_line("stop_at_epoch", 2000, 20, 3, 1, 1, 1).trim_end());
    // Leg 2 resumes at 2000 and stops at the epoch-2 reference's 5000.
    env.set_stop_line("g1", "leg2", stop_line("stop_at_epoch", 3000, 20, 3, 1, 1, 2).trim_end());
    let o = env.run();
    o.assert_code(0);
}

// @spec NC-MUSEUM-HS-034
#[test]
fn the_stop_cursor_of_leg_3_is_the_index_just_past_the_first_end_of_stream_record() {
    // The stream has END_OF_STREAM at index 9999 (and a second 0xFE record after it).
    let env = Env::new("hs034-eos");
    env.put_root("datagen-eos-early-g1", "");
    env.set_stop_line("g1", "leg3", stop_line("end_of_stream", 5000, 40, 6, 3, 2, 4).trim_end());
    env.run().assert_code(0);
    env.set_stop_line("g1", "leg3", stop_line("end_of_stream", 5001, 40, 6, 3, 2, 4).trim_end());
    let o = env.run();
    o.assert_code(1);
    o.assert_stderr_has("stop line records_in is 5001, expected 5000 (stop cursor 10000 - restore cursor 5000)");
}
