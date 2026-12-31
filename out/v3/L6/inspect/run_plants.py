"""Runs the named tests of each plant: first without a plant, then with it. run_plants.py CLONE BUILDLOG OUT.tsv"""
import re, subprocess, sys, os, time, collections
clone, buildlog, out = sys.argv[1:4]
pat = re.compile(r"Executable (?:unittests )?(\S+) \((target/debug/build/(nc-gym-card(?:-oracle)?)/\S+)\)")
exe = {}
for line in open(buildlog):
    m = pat.search(line)
    if m: exe[(m[3], m[1])] = os.path.join(clone, m[2])
C = "nc-gym-card"
T = lambda f: (C, "tests/%s.rs" % f)
LIB = (C, "src/lib.rs")
PLANTS = [
 ("SETTLE-069", T("settle"), ["the_repeat_amount_applies_exactly_when"]),
 ("SETTLE-069b", T("settle"), ["fees::"]),
 ("SETTLE-072", T("settle"), ["f6_one_cent_short_costs", "a_partial_payment_lowers_no_fee"]),
 ("SETTLE-073", T("settle"), ["f8_a_payment_one_second_before", "f13_a_payment_of_the_minimum", "a_partial_payment_lowers_no_fee"]),
 ("SETTLE-074", T("settle"), ["one_statement_brings_one_fee"]),
 ("SETTLE-075", T("settle"), ["f9_a_payment_on_the_second", "one_statement_brings_one_fee"]),
 ("SETTLE-091", T("settle"), ["f14_a_first_amount_of_zero", "f20_with_a_repeat_amount_of_zero", "an_amount_of_zero_charges_nothing"]),
 ("SETTLE-092", T("settle"), ["a_step_credits_43_bits", "owed_numbers_survive_a_due_test"]),
 ("SETTLE-093", T("settle"), ["t6b_an_overtaken_payment", "t6a_an_overtaken_payment"]),
 ("STMT-059", T("settle"), ["the_minimum_payment_of_version_3"]),
 ("STMT-061", T("settle"), ["f12_a_fee_charged_in_the_step", "f17_a_step_that_closes_two"]),
 ("AUTH-056", T("ops"), ["every_sequence_of_five_low_numbers", "long_streams_of_numbers_near"]),
 ("AUTH-074", T("ops"), ["every_sequence_of_five_low_numbers", "long_streams_of_numbers_near"]),
 ("WIRE-141", T("wire"), ["at_version_3_a_late_fee_amount_above_65535"]),
 ("STMT-063", T("proof-core"), ["report_prints_the_statements_of_f0_and_f22"]),
 ("STMT-064", T("proof-core"), ["fees_this_year_adds_up", "a_statement_that_is_cut_in_the_year_after"]),
 ("STMT-075", T("proof-core"), ["fees_this_year_adds_up"]),
 ("STMT-101", T("proof-core"), ["fees_this_year_adds_up"]),
 ("STMT-103", T("proof-core"), ["report_prints_the_statements_of_f0_and_f22", "fees::"]),
 ("INV-002", T("proof-check"), ["v2_v3_and_v4_add_the_fees"]),
 ("INV-003", T("proof-check"), ["v2_v3_and_v4_add_the_fees"]),
 ("INV-004", T("proof-check"), ["v2_v3_and_v4_add_the_fees"]),
 ("INV-013", T("proof-check"), ["v13_leaves_the_fee_bytes_out"]),
 ("INV-019", T("proof-check"), ["v14_v15_v16_and_v21_are_judged"]),
 ("INV-030", T("proof-check"), ["v19_requires_a_minimum"]),
 ("INV-033", T("proof-check"), ["v22_expects_the_owed_numbers", "an_ignored_payment_out_of_turn"]),
 ("INV-036", T("proof-check"), ["v24_reads_fee_mark", "the_look_back_reaches_six"]),
 ("INV-037", T("proof-check"), ["v25_reads_fee_mark"]),
 ("INV-038", T("proof-check"), ["at_version_2_a_fee_byte_breaks_v13_alone", "below_version_3_neither"]),
 ("WIRE-143", T("proof-core"), ["generate_and_run_make_a_stream_of_version_3"]),
 ("RUN-036", LIB, ["a_manifest_of_another_rules_version_is_refused"]),
 ("PROOF-944", T("proof-errors"), ["a_program_that_goes_on_with_its_commit", "only_a_call_of_the_storage_seam"]),
 ("PROOF-1055", T("proof-core"), ["the_counts_of_version_3_leave", "a_run_of_a_worked_example_prints"]),
 ("PROOF-1072", LIB, ["a_program_that_misses_any_stated_value", "each_program_is_held_to_the_worked_examples"]),
 ("PROOF-1079", LIB, ["one_cent_more_for_a_late_account", "each_program_is_held_to_the_fees"]),
 ("PROOF-1081", LIB, ["a_program_that_runs_a_stream_otherwise"]),
 ("PROOF-1179", LIB, ["a_line_with_the_lesser_amount"]),
]
def load(): return open("/proc/loadavg").read().split()[0]
def run(binary, filters, plant):
    env = dict(os.environ); env.pop("NC_INSPECT_PLANT", None)
    if plant: env["NC_INSPECT_PLANT"] = plant
    t = time.time()
    try:
        p = subprocess.run([exe[binary], *filters], cwd=os.path.join(clone, "gym/card-year"), env=env, capture_output=True, text=True, timeout=600)
        text, code = p.stdout + p.stderr, p.returncode
    except subprocess.TimeoutExpired as e:
        text, code = (e.stdout or b"").decode(errors="replace"), "timeout"
    res = dict(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)", text, re.M))
    return code, res, time.time() - t, text
f = open(out, "w"); logs = out + ".log"; L = open(logs, "w")
def put(*x):
    s = "\t".join(str(v) for v in x); print(s, flush=True); f.write(s + "\n"); f.flush()
by = collections.OrderedDict()
for _, b, fl in PLANTS:
    for x in fl: by.setdefault(b, []); by[b].append(x) if x not in by[b] else None
for b, fl in by.items():
    code, res, d, text = run(b, fl, None)
    bad = [n for n, r in res.items() if r != "ok"]
    put("BASELINE", b[1], f"exit {code}", f"{len(res)} tests", f"not ok: {bad}", f"{d:.1f}s", f"load {load()}")
    if code != 0: L.write(f"==== baseline {b[1]}\n{text[-6000:]}\n")
for pid, b, fl in PLANTS:
    code, res, d, text = run(b, fl, pid)
    red = [n for n, r in res.items() if r == "FAILED"]; green = [n for n, r in res.items() if r == "ok"]
    put("RED" if red else "GREEN", pid, b[1], f"exit {code}", "red: " + ", ".join(red), "green: " + ", ".join(green), f"{d:.1f}s", f"load {load()}")
    L.write(f"==== {pid} exit {code}\n{text[-5000:]}\n"); L.flush()
