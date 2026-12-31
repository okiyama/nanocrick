#!/usr/bin/env python3
"""plants4b.py CLONE apply|run : the survivors of the inspection of L4a, over the clone that has plants4.py. The edits are the
inspector's. The table and the runner are those of plants4.py."""
import sys
N='/home/julian/Projects/nanocrick-notes/out/v4/L4b/'
src=open(N+'plants4.py').read()
K='src/proof/check.rs'; on=lambda n:f'crate::plant("{n}")'
EDITS_B=[
(K,"pub fn check_image(input: &CheckInput<'_>) -> CheckReport {\n",f'''pub fn check_image(input: &CheckInput<'_>) -> CheckReport {{
    let mut report = judged(input);
    let mut mute = |of: &[u8]| report.violations.retain(|v| !of.iter().any(|n| v.invariant == Invariant::V(*n)));
    if input.constants.rules_version() == 4 {{
        if {on("V26-WITH-PREV")} && input.previous.is_some() {{ mute(&[26]); }}
        if {on("WF-MUTE")} && input.well_formed {{ mute(&[26, 28, 29]); }}
    }}
    report
}}
fn judged(input: &CheckInput<'_>) -> CheckReport {{
'''),
(K,'    let p = if last == 0 { c.start_ns() } else { last };\n    // The stored',f'    let p = if last == 0 {{ c.start_ns() }} else {{ last }};\n    let p = if {on("V26-HEADER")} {{ input.header.barrier_timestamp_ns }} else {{ p }};\n    // The stored'),
(K,'to == state::CLEARED || to == state::EXPIRED && rules_version >= 4,',f'to == state::CLEARED || to == state::EXPIRED && (rules_version >= 4 || rules_version == 2 && {on("V18-AT-2")}),'),
(K,'            if c.rules_version() >= 4 {\n                let expected = format_args!("{} or {}"',f'            if c.rules_version() >= 4 || c.rules_version() == 2 && {on("V11-AT-2")} {{\n                let expected = format_args!("{{}} or {{}}"'),
('src/proof/digest.rs','        digest: digest(&egress, &dlq, &export),',f'        digest: if constants.rules_version() == 4 && {on("DIGEST-DLQ")} {{ digest(&egress, &[], &export) }} else {{ digest(&egress, &dlq, &export) }},'),
]
E='proof-check expiry::'
A=E+'v26_is_judged_beside_an_earlier_image_and_in_a_well_formed_stream'
RUNS_B=[('PROOF-1197, LIFE-029','V26-WITH-PREV',A),('PROOF-1197','WF-MUTE',A),('LIFE-029','V26-HEADER',E+'v26_reads_the_last_step_and_not_the_barrier'),
('INV-018','V18-AT-2',E+'v18_allows_a_hold_to_end_by_time_at_version_4_only'),('INV-011','V11-AT-2',E+'below_version_4_v11_allows_the_state_cleared_alone'),
('PROOF-585','DIGEST-DLQ','proof-matrix expiry::a_run_of_hostile_expiry_prints_the_digest_of_its_three_files_the_dead_letters_among_them')]
exec(compile(src.replace('def test(plant','EDITS=EDITS_B; RUNS=RUNS_B\ndef test(plant',1),'plants4.py','exec'))
