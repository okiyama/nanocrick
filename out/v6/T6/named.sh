#!/usr/bin/env bash
# named.sh: every Rust test that reads a page under docs/intent/gym/card-year, but those of proof-evidence
t(){ cargo test --offline -p nc-gym-card "$@"; echo "== exit $? : $*"; }
t --test proof-errors the_design_names_a_defective_subject_for_every_assertion
t --test proof-core every_line_of_the_world_leaf_at_scale_release_has_an_ignored_test
t --test proof-check -- the_planted_expiries_are_the_rows_of_the_design the_wrong_programs_are_the_rows_of_the_table_in_the_rules
t --lib proof::compare::payments::tests::
t --test request-limit examples
