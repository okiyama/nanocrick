#!/bin/bash
# ignored.sh short|long : the ignored tests that the plan lists, in the release build, one by one with their times.
bad=0
one() { local t=$SECONDS; echo "== $*"; cargo test --release -p nc-gym-card "$1" ${2:+"$2"} -- --ignored --exact "${@:3}" 2>&1 | grep -E '^test |panicked|assert'; [ ${PIPESTATUS[0]} = 0 ] || { bad=1; echo FAILED; }; echo "$((SECONDS-t)) s, load $(cut -d' ' -f1 /proc/loadavg)"; }
if [ "$1" = short ]; then
  one --lib "" proof::compare::worlds::tests::scale_release_the_cases_of_the_suite_over_the_two_world_sets_run_the_comparison_of_this_file proof::compare::worlds::tests::scale_release_a_defective_pipeline_fails_a_case_of_the_suite_over_january
  one --test alloc scale_release_no_operator_and_no_tick_of_the_handler_allocates_in_any_case
  one --test proof-compare scale_release_january_under_another_seed_agrees_with_the_oracle_at_its_32_savepoints scale_release_a_month_is_compared_at_every_savepoint_within_900_mb_of_address_space
  one --test proof-compare scale_long_the_year_agrees_with_the_oracle_at_its_367_savepoints
  one --test world-params pay::scale_release_the_year_expects_90_to_97_percent_of_its_requests_approved pay::scale_release_every_month_of_the_year_holds_a_request_declined_for_funds
  one --test proof-errors scale_release_the_suite_passes
  one --test proof-sim both_suites_find_nothing_at_scale_release
else
  one --test proof-errors scale_long_the_suite_passes
  one --test proof-sim both_suites_find_nothing_at_scale_long
fi
echo "bad $bad"; exit $bad
